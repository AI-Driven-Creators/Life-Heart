use tauri::State;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use crate::AppState;
use crate::services::MusicState;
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

// ============================================
// 背景音樂播放器指令
// Android: 使用 rodio 原生播放
// Windows: 返回 base64 資料由前端播放
// ============================================

/// 音樂播放結果
#[derive(serde::Serialize)]
#[serde(tag = "type")]
pub enum MusicPlayResult {
    /// Android: 後端已開始播放
    NativePlayback,
    /// Windows: 返回 base64 資料供前端播放
    Base64Data { data: String },
}

/// 載入音樂檔案為 base64（供 Windows 使用）
#[cfg(not(target_os = "android"))]
fn load_music_as_base64(source: &str, is_local: bool, state: &AppState) -> Result<String, String> {
    use std::path::Path;

    if is_local {
        // 本地檔案
        let path = Path::new(source);
        if !path.exists() {
            return Err(format!("File not found: {}", source));
        }
        match std::fs::read(path) {
            Ok(data) => Ok(STANDARD.encode(&data)),
            Err(e) => Err(format!("Failed to read file: {}", e)),
        }
    } else {
        // 內建檔案：重用 get_music_file_data 的邏輯
        let mut possible_paths: Vec<PathBuf> = vec![
            PathBuf::from(format!("assets/music/{}", source)),
            PathBuf::from(format!("src-tauri/assets/music/{}", source)),
            PathBuf::from(format!("../assets/music/{}", source)),
        ];

        if let Some(ref resource_dir) = state.resource_dir {
            possible_paths.insert(0, resource_dir.join("music").join(source));
        }

        for path in &possible_paths {
            if path.exists() {
                match std::fs::read(path) {
                    Ok(data) => {
                        info!("[Audio] Loaded music for frontend: {:?} ({} bytes)", path, data.len());
                        return Ok(STANDARD.encode(&data));
                    }
                    Err(e) => {
                        error!("[Audio] Failed to read {:?}: {}", path, e);
                    }
                }
            }
        }

        Err(format!("Music file not found: {}", source))
    }
}

/// 播放音樂
/// source: 檔案名稱（內建）或完整路徑（本地）
/// is_local: true 表示本地檔案，false 表示內建資源
///
/// Android: 使用 rodio 後端播放，返回 NativePlayback
/// Windows: 返回 Base64Data 供前端播放
#[tauri::command]
pub async fn music_play(source: String, is_local: bool, state: State<'_, AppState>) -> Result<MusicPlayResult, String> {
    #[cfg(target_os = "android")]
    {
        state.music_player.play(&source, is_local)
            .map_err(|e| e.to_string())?;
        Ok(MusicPlayResult::NativePlayback)
    }

    #[cfg(not(target_os = "android"))]
    {
        // Windows: 載入 base64 資料，同時追蹤狀態
        let data = load_music_as_base64(&source, is_local, &state)?;
        state.music_player.play(&source, is_local)
            .map_err(|e| e.to_string())?;
        Ok(MusicPlayResult::Base64Data { data })
    }
}

/// 暫停音樂
#[tauri::command]
pub async fn music_pause(state: State<'_, AppState>) -> Result<(), String> {
    state.music_player.pause()
        .map_err(|e| e.to_string())
}

/// 繼續播放
#[tauri::command]
pub async fn music_resume(state: State<'_, AppState>) -> Result<(), String> {
    state.music_player.resume()
        .map_err(|e| e.to_string())
}

/// 停止播放
#[tauri::command]
pub async fn music_stop(state: State<'_, AppState>) -> Result<(), String> {
    state.music_player.stop()
        .map_err(|e| e.to_string())
}

/// 設定音量 (0.0 - 1.0)
#[tauri::command]
pub async fn music_set_volume(volume: f32, state: State<'_, AppState>) -> Result<(), String> {
    state.music_player.set_volume(volume)
        .map_err(|e| e.to_string())
}

/// 取得播放狀態
#[tauri::command]
pub async fn music_get_state(state: State<'_, AppState>) -> Result<MusicState, String> {
    Ok(state.music_player.get_state())
}
