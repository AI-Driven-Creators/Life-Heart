use tauri::State;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Serialize;
use crate::AppState;
use crate::models::{Course, CourseProgress, CourseSettings, Scene, SceneType};

/// 獲取可用課程列表
#[tauri::command]
pub async fn get_courses() -> Result<Vec<Course>, String> {
    // TODO: 從檔案或資料庫載入課程列表
    // 暫時返回預設課程
    Ok(vec![
        Course {
            id: "self_awareness_10min".to_string(),
            title: "自我覺察 10 分鐘".to_string(),
            description: "快速的自我覺察練習，適合忙碌時刻".to_string(),
            duration_minutes: 10,
            scenes: vec![],  // 將從 JSON 檔案載入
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
    let course = load_course(&course_id).await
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

/// 載入課程內容（從 JSON 檔案）
async fn load_course(course_id: &str) -> Result<Course, Box<dyn std::error::Error + Send + Sync>> {
    // 嘗試多個可能的路徑
    let possible_paths = vec![
        // 開發時的路徑
        format!("assets/courses/{}.json", course_id),
        format!("src-tauri/assets/courses/{}.json", course_id),
        // 相對於執行檔的路徑
        format!("../assets/courses/{}.json", course_id),
        // Windows 完整路徑
        format!("D:/lifeup/life_heart/src-tauri/assets/courses/{}.json", course_id),
    ];

    for path in &possible_paths {
        if let Ok(content) = tokio::fs::read_to_string(path).await {
            println!("Loaded course from: {}", path);
            let course: Course = serde_json::from_str(&content)?;
            return Ok(course);
        }
    }

    println!("Could not find course file, tried: {:?}", possible_paths);

    // 如果檔案不存在，返回預設課程結構（包含一個測試場景）
    Ok(Course {
        id: course_id.to_string(),
        title: match course_id {
            "self_awareness_10min" => "自我覺察 10 分鐘".to_string(),
            "self_awareness_30min" => "自我覺察 30 分鐘".to_string(),
            _ => "未知課程".to_string(),
        },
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
