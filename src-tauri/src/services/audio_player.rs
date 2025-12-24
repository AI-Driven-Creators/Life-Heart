use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AudioError {
    #[error("Audio error: {0}")]
    GeneralError(String),
}

/// 音訊狀態（簡化版，實際播放由前端處理）
/// MVP 階段：音訊播放由前端 Web Audio API 處理
/// 後端只負責狀態追蹤和音量設定
#[derive(Clone)]
pub struct AudioPlayer {
    voice_volume: Arc<Mutex<f32>>,
    music_volume: Arc<Mutex<f32>>,
    is_playing: Arc<Mutex<bool>>,
    is_ducked: Arc<Mutex<bool>>,
}

impl AudioPlayer {
    pub fn new() -> Result<Self, AudioError> {
        Ok(Self {
            voice_volume: Arc::new(Mutex::new(1.0)),
            music_volume: Arc::new(Mutex::new(0.5)),
            is_playing: Arc::new(Mutex::new(false)),
            is_ducked: Arc::new(Mutex::new(false)),
        })
    }

    /// 設置語音音量 (0.0 - 1.0)
    pub fn set_voice_volume(&self, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        if let Ok(mut v) = self.voice_volume.lock() {
            *v = volume;
        }
    }

    /// 設置音樂音量 (0.0 - 1.0)
    pub fn set_music_volume(&self, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        if let Ok(mut v) = self.music_volume.lock() {
            *v = volume;
        }
    }

    /// 獲取音量設定
    pub fn get_volumes(&self) -> (f32, f32) {
        let voice = self.voice_volume.lock().map(|v| *v).unwrap_or(1.0);
        let music = self.music_volume.lock().map(|v| *v).unwrap_or(0.5);
        (voice, music)
    }

    /// 設置播放狀態
    pub fn set_playing(&self, playing: bool) {
        if let Ok(mut p) = self.is_playing.lock() {
            *p = playing;
        }
    }

    /// 檢查是否正在播放
    pub fn is_playing(&self) -> bool {
        self.is_playing.lock().map(|p| *p).unwrap_or(false)
    }

    /// 降低音樂音量（講話時）
    pub fn duck_music(&self) {
        if let Ok(mut d) = self.is_ducked.lock() {
            *d = true;
        }
    }

    /// 恢復音樂音量
    pub fn unduck_music(&self) {
        if let Ok(mut d) = self.is_ducked.lock() {
            *d = false;
        }
    }

    /// 檢查是否正在 ducking
    pub fn is_ducked(&self) -> bool {
        self.is_ducked.lock().map(|d| *d).unwrap_or(false)
    }

    /// 暫停（狀態追蹤）
    pub fn pause_all(&self) {
        self.set_playing(false);
    }

    /// 繼續（狀態追蹤）
    pub fn resume_all(&self) {
        self.set_playing(true);
    }

    /// 停止（狀態追蹤）
    pub fn stop_all(&self) {
        self.set_playing(false);
        self.unduck_music();
    }
}

// 實現 Send 和 Sync（因為只使用 Arc<Mutex>）
unsafe impl Send for AudioPlayer {}
unsafe impl Sync for AudioPlayer {}
