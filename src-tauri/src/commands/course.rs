use tauri::State;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Serialize;
use std::path::PathBuf;
use crate::AppState;
use crate::models::{Course, CourseProgress, CourseSettings, Scene, SceneType};

// 嵌入課程 JSON（確保 Android 上也能讀取）
const COURSE_SELF_AWARENESS_10MIN: &str = include_str!("../../assets/courses/self_awareness_10min.json");
const COURSE_SELF_AWARENESS_30MIN: &str = include_str!("../../assets/courses/self_awareness_30min.json");
const COURSE_STRESS_10MIN: &str = include_str!("../../assets/courses/stress_10min.json");
const COURSE_STRESS_30MIN: &str = include_str!("../../assets/courses/stress_30min.json");
const COURSE_RELATIONSHIP_10MIN: &str = include_str!("../../assets/courses/relationship_10min.json");
const COURSE_RELATIONSHIP_30MIN: &str = include_str!("../../assets/courses/relationship_30min.json");
const COURSE_GOAL_10MIN: &str = include_str!("../../assets/courses/goal_10min.json");
const COURSE_GOAL_30MIN: &str = include_str!("../../assets/courses/goal_30min.json");

/// 取得嵌入的課程 JSON
fn get_embedded_course(course_id: &str) -> Option<&'static str> {
    match course_id {
        "self_awareness_10min" => Some(COURSE_SELF_AWARENESS_10MIN),
        "self_awareness_30min" => Some(COURSE_SELF_AWARENESS_30MIN),
        "stress_10min" => Some(COURSE_STRESS_10MIN),
        "stress_30min" => Some(COURSE_STRESS_30MIN),
        "relationship_10min" => Some(COURSE_RELATIONSHIP_10MIN),
        "relationship_30min" => Some(COURSE_RELATIONSHIP_30MIN),
        "goal_10min" => Some(COURSE_GOAL_10MIN),
        "goal_30min" => Some(COURSE_GOAL_30MIN),
        _ => None,
    }
}

/// 獲取可用課程列表
#[tauri::command]
pub async fn get_courses() -> Result<Vec<Course>, String> {
    // 返回所有可用課程
    Ok(vec![
        // 壓力主題
        Course {
            id: "stress_10min".to_string(),
            title: "壓力釋放 10 分鐘".to_string(),
            description: "快速釋放壓力，找回內在平靜".to_string(),
            duration_minutes: 10,
            scenes: vec![],
        },
        Course {
            id: "stress_30min".to_string(),
            title: "壓力釋放 30 分鐘".to_string(),
            description: "深度探索壓力來源，建立釋放機制".to_string(),
            duration_minutes: 30,
            scenes: vec![],
        },
        // 關係主題
        Course {
            id: "relationship_10min".to_string(),
            title: "關係釐清 10 分鐘".to_string(),
            description: "快速釐清關係中的感受與需求".to_string(),
            duration_minutes: 10,
            scenes: vec![],
        },
        Course {
            id: "relationship_30min".to_string(),
            title: "關係釐清 30 分鐘".to_string(),
            description: "深度探索關係議題，找到連結方式".to_string(),
            duration_minutes: 30,
            scenes: vec![],
        },
        // 目標主題
        Course {
            id: "goal_10min".to_string(),
            title: "目標聚焦 10 分鐘".to_string(),
            description: "快速連結內在動機，找到下一步".to_string(),
            duration_minutes: 10,
            scenes: vec![],
        },
        Course {
            id: "goal_30min".to_string(),
            title: "目標聚焦 30 分鐘".to_string(),
            description: "深度探索目標意義，突破阻礙".to_string(),
            duration_minutes: 30,
            scenes: vec![],
        },
        // 自我覺察主題
        Course {
            id: "self_awareness_10min".to_string(),
            title: "自我覺察 10 分鐘".to_string(),
            description: "快速的自我覺察練習，適合忙碌時刻".to_string(),
            duration_minutes: 10,
            scenes: vec![],
        },
        Course {
            id: "self_awareness_30min".to_string(),
            title: "自我覺察 30 分鐘".to_string(),
            description: "完整的自我覺察體驗，深度探索內心".to_string(),
            duration_minutes: 30,
            scenes: vec![],
        },
    ])
}

/// 開始課程
#[tauri::command]
pub async fn start_course(
    course_id: String,
    settings: CourseSettings,
    state: State<'_, AppState>,
) -> Result<(), String> {
    // 載入課程內容
    let course = load_course(&course_id, state.resource_dir.as_ref()).await
        .map_err(|e| e.to_string())?;

    // 載入到引擎
    state.course_engine.load_course(course, settings).await;

    // 開始播放
    state.course_engine.start().await
        .map_err(|e| format!("{:?}", e))?;

    Ok(())
}

/// 暫停課程
#[tauri::command]
pub async fn pause_course(state: State<'_, AppState>) -> Result<(), String> {
    state.course_engine.pause().await;
    Ok(())
}

/// 繼續課程
#[tauri::command]
pub async fn resume_course(state: State<'_, AppState>) -> Result<(), String> {
    state.course_engine.resume().await;
    Ok(())
}

/// 停止課程
#[tauri::command]
pub async fn stop_course(state: State<'_, AppState>) -> Result<(), String> {
    state.course_engine.stop().await;
    Ok(())
}

/// 獲取課程進度
#[tauri::command]
pub async fn get_course_progress(state: State<'_, AppState>) -> Result<Option<CourseProgress>, String> {
    Ok(state.course_engine.get_progress().await)
}

/// 前進到下一個場景
#[tauri::command]
pub async fn next_scene(state: State<'_, AppState>) -> Result<bool, String> {
    state.course_engine.next_scene().await
        .map_err(|e| format!("{:?}", e))
}

/// 重播上一個場景
#[tauri::command]
pub async fn replay_previous_scene(state: State<'_, AppState>) -> Result<(), String> {
    state.course_engine.replay_previous().await
        .map_err(|e| format!("{:?}", e))
}

/// 當前場景資訊（含音訊）
#[derive(Serialize)]
pub struct SceneWithAudio {
    pub scene: Scene,
    pub scene_index: usize,
    pub total_scenes: usize,
    pub audio_base64: Option<String>,  // TTS 音訊 (base64 WAV)
}

/// 獲取當前場景並合成語音
#[tauri::command]
pub async fn get_current_scene_with_audio(state: State<'_, AppState>) -> Result<Option<SceneWithAudio>, String> {
    // 獲取當前場景
    let scene = state.course_engine.get_current_scene().await;
    let progress = state.course_engine.get_progress().await;

    match (scene, progress) {
        (Some(scene), Some(progress)) => {
            // 獲取當前設定
            let settings = state.course_engine.get_settings().await;
            let voice = settings.voice_type.as_str();
            let speed = settings.speed;

            // 如果是講述類場景，合成語音
            let audio_base64 = match scene.scene_type {
                SceneType::Narration | SceneType::Prompt | SceneType::Breathing => {
                    if let Some(ref text) = scene.content {
                        match state.tts_manager.synthesize_with_options(text, voice, speed).await {
                            Ok(audio_data) => Some(STANDARD.encode(&audio_data)),
                            Err(e) => {
                                eprintln!("TTS synthesis failed: {:?}", e);
                                None
                            }
                        }
                    } else {
                        None
                    }
                }
                _ => None,
            };

            Ok(Some(SceneWithAudio {
                scene,
                scene_index: progress.current_scene_index,
                total_scenes: progress.total_scenes,
                audio_base64,
            }))
        }
        _ => Ok(None),
    }
}

/// 載入課程內容（優先使用嵌入的 JSON，確保 Android 相容）
async fn load_course(course_id: &str, _resource_dir: Option<&PathBuf>) -> Result<Course, Box<dyn std::error::Error + Send + Sync>> {
    // 優先使用嵌入的課程（Android 上檔案系統無法讀取打包的資源）
    if let Some(json_str) = get_embedded_course(course_id) {
        let course: Course = serde_json::from_str(json_str)?;
        println!("Loaded embedded course: {} ({} scenes)", course_id, course.scenes.len());
        return Ok(course);
    }

    println!("Course not found in embedded data: {}", course_id);

    // 備援：返回預設課程結構
    let title = match course_id {
        "stress_10min" => "壓力釋放 10 分鐘",
        "stress_30min" => "壓力釋放 30 分鐘",
        "relationship_10min" => "關係釐清 10 分鐘",
        "relationship_30min" => "關係釐清 30 分鐘",
        "goal_10min" => "目標聚焦 10 分鐘",
        "goal_30min" => "目標聚焦 30 分鐘",
        "self_awareness_10min" => "自我覺察 10 分鐘",
        "self_awareness_30min" => "自我覺察 30 分鐘",
        _ => "未知課程",
    };

    Ok(Course {
        id: course_id.to_string(),
        title: title.to_string(),
        description: "".to_string(),
        duration_minutes: if course_id.contains("10min") { 10 } else { 30 },
        scenes: vec![
            Scene {
                id: "test_scene".to_string(),
                scene_type: SceneType::Narration,
                content: Some("歡迎來到心靈課程。深吸一口氣，放鬆。".to_string()),
                duration_seconds: 10,
                music_cue: None,
            },
        ],
    })
}
