use tauri::State;
use crate::AppState;
use base64::{Engine as _, engine::general_purpose::STANDARD};

/// 檢查 TTS 服務是否可用
#[tauri::command]
pub async fn check_tts_service(state: State<'_, AppState>) -> Result<bool, String> {
    Ok(state.tts_manager.check_service().await)
}

/// 合成語音（返回音檔的 base64 編碼）
#[tauri::command]
pub async fn synthesize_speech(text: String, state: State<'_, AppState>) -> Result<String, String> {
    let audio_data = state.tts_manager.synthesize(&text).await
        .map_err(|e| e.to_string())?;

    // 將音檔轉換為 base64
    Ok(STANDARD.encode(&audio_data))
}

/// 合成語音（返回 base64，前端負責播放）
#[tauri::command]
pub async fn speak(text: String, state: State<'_, AppState>) -> Result<String, String> {
    let audio_data = state.tts_manager.synthesize(&text).await
        .map_err(|e| e.to_string())?;

    // 返回 base64 編碼的音訊數據
    Ok(STANDARD.encode(&audio_data))
}
