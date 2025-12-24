use tauri::State;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use crate::AppState;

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
pub async fn get_music_files() -> Result<Vec<String>, String> {
    // 嘗試多個可能的路徑
    let possible_dirs = vec![
        "assets/music",
        "src-tauri/assets/music",
        "../assets/music",
        "D:/lifeup/life_heart/src-tauri/assets/music",
    ];

    for dir in &possible_dirs {
        if let Ok(entries) = std::fs::read_dir(dir) {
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
                println!("Found {} music files in {}", files.len(), dir);
                return Ok(files);
            }
        }
    }

    println!("No music files found in any directory");
    Ok(vec![])
}

/// 獲取音樂檔案資料 (base64)
#[tauri::command]
pub async fn get_music_file_data(filename: String) -> Result<String, String> {
    let possible_paths = vec![
        format!("assets/music/{}", filename),
        format!("src-tauri/assets/music/{}", filename),
        format!("../assets/music/{}", filename),
        format!("D:/lifeup/life_heart/src-tauri/assets/music/{}", filename),
    ];

    for path in &possible_paths {
        if let Ok(data) = std::fs::read(path) {
            println!("Loaded music file: {} ({} bytes)", path, data.len());
            return Ok(STANDARD.encode(&data));
        }
    }

    Err(format!("Music file not found: {}", filename))
}
