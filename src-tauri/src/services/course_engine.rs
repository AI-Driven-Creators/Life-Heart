use std::sync::Arc;
use tokio::sync::Mutex;

use crate::models::{
    Course, CourseProgress, CourseSettings, PlaybackState, Scene, SceneType,
};
use super::{AudioPlayer, TtsManager, TtsError};

/// 課程引擎錯誤
#[derive(Debug)]
pub enum CourseEngineError {
    Tts(TtsError),
    NoCourseLoaded,
    InvalidSceneIndex,
}

impl From<TtsError> for CourseEngineError {
    fn from(e: TtsError) -> Self {
        CourseEngineError::Tts(e)
    }
}

/// 課程引擎狀態
struct EngineState {
    current_course: Option<Course>,
    current_scene_index: usize,
    elapsed_seconds: u32,
    state: PlaybackState,
    settings: CourseSettings,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            current_course: None,
            current_scene_index: 0,
            elapsed_seconds: 0,
            state: PlaybackState::Idle,
            settings: CourseSettings::default(),
        }
    }
}

/// 課程引擎
pub struct CourseEngine {
    audio_player: Arc<AudioPlayer>,
    tts_manager: Arc<TtsManager>,
    state: Arc<Mutex<EngineState>>,
}

impl CourseEngine {
    /// 建立新的課程引擎
    pub fn new(audio_player: Arc<AudioPlayer>, tts_manager: Arc<TtsManager>) -> Self {
        Self {
            audio_player,
            tts_manager,
            state: Arc::new(Mutex::new(EngineState::default())),
        }
    }

    /// 載入課程
    pub async fn load_course(&self, course: Course, settings: CourseSettings) {
        let mut state = self.state.lock().await;
        state.current_course = Some(course);
        state.current_scene_index = 0;
        state.elapsed_seconds = 0;
        state.state = PlaybackState::Idle;
        state.settings = settings;
    }

    /// 開始課程
    pub async fn start(&self) -> Result<(), CourseEngineError> {
        {
            let mut state = self.state.lock().await;
            if state.current_course.is_none() {
                return Err(CourseEngineError::NoCourseLoaded);
            }
            state.state = PlaybackState::Playing;
            state.current_scene_index = 0;
        }

        self.audio_player.set_playing(true);
        Ok(())
    }

    /// 暫停課程
    pub async fn pause(&self) {
        let mut state = self.state.lock().await;
        if let PlaybackState::Playing = state.state {
            state.state = PlaybackState::Paused;
            self.audio_player.pause_all();
        }
    }

    /// 繼續課程
    pub async fn resume(&self) {
        let mut state = self.state.lock().await;
        if let PlaybackState::Paused = state.state {
            state.state = PlaybackState::Playing;
            self.audio_player.resume_all();
        }
    }

    /// 獲取當前場景
    pub async fn get_current_scene(&self) -> Option<Scene> {
        let state = self.state.lock().await;
        let course = state.current_course.as_ref()?;

        if state.current_scene_index < course.scenes.len() {
            Some(course.scenes[state.current_scene_index].clone())
        } else {
            None
        }
    }

    /// 前進到下一個場景
    pub async fn next_scene(&self) -> Result<bool, CourseEngineError> {
        let should_continue = {
            let mut state = self.state.lock().await;

            if state.current_course.is_none() {
                return Err(CourseEngineError::NoCourseLoaded);
            }

            let total_scenes = state.current_course.as_ref().unwrap().scenes.len();
            state.current_scene_index += 1;

            if state.current_scene_index >= total_scenes {
                state.state = PlaybackState::Completed;
                false
            } else {
                state.state = PlaybackState::Playing;
                true
            }
        };

        if !should_continue {
            self.audio_player.stop_all();
        }

        Ok(should_continue)
    }

    /// 重播上一個場景
    pub async fn replay_previous(&self) -> Result<(), CourseEngineError> {
        {
            let mut state = self.state.lock().await;
            if state.current_scene_index > 0 {
                state.current_scene_index -= 1;
            }
            state.state = PlaybackState::Playing;
        }

        Ok(())
    }

    /// 獲取課程進度
    pub async fn get_progress(&self) -> Option<CourseProgress> {
        let state = self.state.lock().await;
        let course = state.current_course.as_ref()?;

        let total_seconds: u32 = course.scenes.iter()
            .map(|s| s.duration_seconds)
            .sum();

        Some(CourseProgress {
            course_id: course.id.clone(),
            current_scene_index: state.current_scene_index,
            total_scenes: course.scenes.len(),
            elapsed_seconds: state.elapsed_seconds,
            total_seconds,
            state: state.state.clone(),
        })
    }

    /// 獲取當前狀態
    pub async fn get_state(&self) -> PlaybackState {
        let state = self.state.lock().await;
        state.state.clone()
    }

    /// 獲取當前設定
    pub async fn get_settings(&self) -> CourseSettings {
        let state = self.state.lock().await;
        state.settings.clone()
    }

    /// 停止課程
    pub async fn stop(&self) {
        let mut state = self.state.lock().await;
        state.state = PlaybackState::Idle;
        state.current_scene_index = 0;
        state.elapsed_seconds = 0;
        self.audio_player.stop_all();
    }

    /// 更新播放時間
    pub async fn tick(&self, delta_seconds: u32) {
        let mut state = self.state.lock().await;
        if let PlaybackState::Playing | PlaybackState::Silence { .. } = state.state {
            state.elapsed_seconds += delta_seconds;
        }
    }

    /// 合成當前場景的語音
    pub async fn synthesize_current_scene(&self) -> Result<Option<Vec<u8>>, CourseEngineError> {
        let scene = self.get_current_scene().await;

        if let Some(scene) = scene {
            match scene.scene_type {
                SceneType::Narration | SceneType::Prompt | SceneType::Breathing => {
                    if let Some(text) = &scene.content {
                        let audio_data = self.tts_manager.synthesize(text).await?;
                        return Ok(Some(audio_data));
                    }
                }
                _ => {}
            }
        }

        Ok(None)
    }
}
