use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;

pub mod models;
pub mod services;
pub mod commands;
pub mod db;
pub mod config;

use services::{AudioPlayer, TtsManager, OpenAiTtsService, CourseEngine, MusicPlayer};
use db::Database;
use config::Config;

/// 應用程式狀態
pub struct AppState {
    pub database: Database,
    pub audio_player: Arc<AudioPlayer>,
    pub tts_manager: Arc<TtsManager>,
    pub course_engine: Arc<CourseEngine>,
    pub music_player: Arc<MusicPlayer>,
    pub resource_dir: Option<PathBuf>,
}

impl AppState {
    pub fn new(app_data_dir: PathBuf, resource_dir: Option<PathBuf>) -> Result<Self, Box<dyn std::error::Error>> {
        // 確保資料目錄存在
        std::fs::create_dir_all(&app_data_dir)?;

        // 載入配置
        let config = Config::load(&app_data_dir, resource_dir.as_ref());

        // 初始化資料庫
        let db_path = app_data_dir.join("life_heart.db");
        let database = Database::new(&db_path)?;

        // 初始化音訊播放器
        let audio_player = Arc::new(AudioPlayer::new()?);

        // 初始化 TTS 服務（帶快取）
        let tts_cache_dir = app_data_dir.join("tts_cache");
        let tts_service = OpenAiTtsService::from_config(
            tts_cache_dir,
            config.openai.api_key,
            &config.openai.voice,
            &config.openai.model,
        );
        let tts_manager = Arc::new(TtsManager::new(Box::new(tts_service)));

        // 初始化課程引擎
        let course_engine = Arc::new(CourseEngine::new(
            Arc::clone(&audio_player),
            Arc::clone(&tts_manager),
        ));

        // 初始化背景音樂播放器
        let music_player = Arc::new(MusicPlayer::new()?);
        music_player.set_resource_dir(resource_dir.clone());

        Ok(Self {
            database,
            audio_player,
            tts_manager,
            course_engine,
            music_player,
            resource_dir,
        })
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // 獲取應用資料目錄
            let app_data_dir = app.path().app_data_dir()
                .expect("Failed to get app data directory");

            // 獲取資源目錄（Android 上是 assets 目錄）
            let resource_dir = app.path().resource_dir().ok();

            // 初始化應用狀態
            let state = AppState::new(app_data_dir, resource_dir)
                .expect("Failed to initialize app state");

            app.manage(state);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 音訊命令
            commands::set_voice_volume,
            commands::set_music_volume,
            commands::get_volumes,
            commands::pause_audio,
            commands::resume_audio,
            commands::stop_audio,
            commands::play_music,
            commands::get_audio_state,
            commands::get_music_files,
            commands::get_music_file_data,
            // 背景音樂播放器命令
            commands::music_play,
            commands::music_pause,
            commands::music_resume,
            commands::music_stop,
            commands::music_set_volume,
            commands::music_get_state,
            // TTS 命令
            commands::check_tts_service,
            commands::synthesize_speech,
            commands::speak,
            // 課程命令
            commands::get_courses,
            commands::start_course,
            commands::pause_course,
            commands::resume_course,
            commands::stop_course,
            commands::get_course_progress,
            commands::next_scene,
            commands::replay_previous_scene,
            commands::get_current_scene_with_audio,
            // 卡片命令
            commands::save_card,
            commands::get_cards,
            commands::get_card,
            commands::toggle_action_completed,
            commands::update_card,
            commands::delete_card,
            commands::get_cards_by_date_range,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
