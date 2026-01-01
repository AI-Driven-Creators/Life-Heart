use tauri::State;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use crate::AppState;
use std::path::PathBuf;
use log::{info, error};

/// 設置語音音量
#[tauri::command]
pub async fn set_voice_volume(volume: f32, state: State<'_, AppState>) -> Result<(), String> {
    state.audio_player.set_voice_volume(volume);
    Ok(())
}

/// 設置音樂音量
#[tauri::command]
pub async fn set_music_volume(volume: f32, state: State<'_, AppState>) -> Result<(), String> {
    state.audio_player.set_music_volume(volume);
    Ok(())
}

/// 獲取當前音量設定
#[tauri::command]
pub async fn get_volumes(state: State<'_, AppState>) -> Result<(f32, f32), String> {
    Ok(state.audio_player.get_volumes())
}

/// 暫停所有音訊（狀態更新，實際暫停由前端處理）
#[tauri::command]
pub async fn pause_audio(state: State<'_, AppState>) -> Result<(), String> {
    state.audio_player.pause_all();
    Ok(())
}

/// 繼續所有音訊（狀態更新，實際播放由前端處理）
#[tauri::command]
pub async fn resume_audio(state: State<'_, AppState>) -> Result<(), String> {
    state.audio_player.resume_all();
    Ok(())
}

/// 停止所有音訊（狀態更新，實際停止由前端處理）
#[tauri::command]
pub async fn stop_audio(state: State<'_, AppState>) -> Result<(), String> {
    state.audio_player.stop_all();
    Ok(())
}

/// 播放背景音樂（MVP 階段：返回音樂檔案路徑，由前端播放）
#[tauri::command]
pub async fn play_music(path: String, _should_loop: bool, _state: State<'_, AppState>) -> Result<String, String> {
    // MVP 階段：返回音樂檔案路徑供前端使用
    Ok(path)
}

/// 獲取音訊播放狀態
#[tauri::command]
pub async fn get_audio_state(state: State<'_, AppState>) -> Result<AudioState, String> {
    Ok(AudioState {
        is_playing: state.audio_player.is_playing(),
        is_ducked: state.audio_player.is_ducked(),
        voice_volume: state.audio_player.get_volumes().0,
        music_volume: state.audio_player.get_volumes().1,
    })
}

#[derive(serde::Serialize)]
pub struct AudioState {
    pub is_playing: bool,
    pub is_ducked: bool,
    pub voice_volume: f32,
    pub music_volume: f32,
}

/// 獲取背景音樂檔案列表
#[tauri::command]
pub async fn get_music_files(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    info!("[Audio] get_music_files called");
    info!("[Audio] resource_dir: {:?}", state.resource_dir);

    // 嘗試多個可能的路徑
    let mut possible_dirs: Vec<String> = vec![
        "assets/music".to_string(),
        "src-tauri/assets/music".to_string(),
        "../assets/music".to_string(),
    ];

    // 添加 resource_dir 路徑（Android 上的 assets）
    if let Some(ref resource_dir) = state.resource_dir {
        possible_dirs.insert(0, resource_dir.join("music").to_string_lossy().to_string());
    }

    for dir in &possible_dirs {
        let dir_path = std::path::Path::new(dir);
        let exists = dir_path.exists();
        info!("[Audio] Checking music dir: {}, exists: {}", dir, exists);

        if !exists {
            continue;
        }

        match std::fs::read_dir(dir) {
            Ok(entries) => {
                let mut files: Vec<String> = entries
                    .filter_map(|e| e.ok())
                    .filter(|e| {
                        e.path()
                            .extension()
                            .map(|ext| ext.to_string_lossy().to_lowercase() == "mp3")
                            .unwrap_or(false)
                    })
                    .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
                    .collect();

                if !files.is_empty() {
                    files.sort();  // 按名稱排序
                    info!("[Audio] Found {} music files in {}", files.len(), dir);
                    return Ok(files);
                }
            }
            Err(e) => {
                error!("[Audio] Failed to read dir {}: {}", dir, e);
            }
        }
    }

    error!("[Audio] No music files found in any directory, tried: {:?}", possible_dirs);
    Ok(vec![])
}

/// 獲取音樂檔案資料 (base64)
#[tauri::command]
pub async fn get_music_file_data(filename: String, state: State<'_, AppState>) -> Result<String, String> {
    info!("[Audio] get_music_file_data called for: {}", filename);
    info!("[Audio] resource_dir: {:?}", state.resource_dir);

    let mut possible_paths: Vec<PathBuf> = vec![
        PathBuf::from(format!("assets/music/{}", filename)),
        PathBuf::from(format!("src-tauri/assets/music/{}", filename)),
        PathBuf::from(format!("../assets/music/{}", filename)),
    ];

    // 添加 resource_dir 路徑（Android 上的 assets）
    if let Some(ref resource_dir) = state.resource_dir {
        possible_paths.insert(0, resource_dir.join("music").join(&filename));
    }

    for path in &possible_paths {
        let exists = path.exists();
        info!("[Audio] Trying path: {:?}, exists: {}", path, exists);

        if !exists {
            continue;
        }

        match std::fs::read(path) {
            Ok(data) => {
                info!("[Audio] Successfully loaded: {:?} ({} bytes)", path, data.len());
                return Ok(STANDARD.encode(&data));
            }
            Err(e) => {
                error!("[Audio] Failed to read {:?}: {}", path, e);
            }
        }
    }

    let err_msg = format!(
        "Music file not found: {}. Tried paths: {:?}. resource_dir: {:?}",
        filename, possible_paths, state.resource_dir
    );
    error!("[Audio] {}", err_msg);
    Err(err_msg)
}
