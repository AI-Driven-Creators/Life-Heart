use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use thiserror::Error;
use log::info;

#[cfg(target_os = "android")]
use std::fs::File;
#[cfg(target_os = "android")]
use std::io::BufReader;
#[cfg(target_os = "android")]
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};

#[derive(Error, Debug)]
pub enum MusicPlayerError {
    #[error("Failed to create audio output stream: {0}")]
    StreamError(String),
    #[error("Failed to open audio file: {0}")]
    FileError(String),
    #[error("Failed to decode audio: {0}")]
    DecodeError(String),
    #[error("Player error: {0}")]
    PlayerError(String),
    #[error("Not supported on this platform")]
    NotSupported,
}

/// 音樂播放狀態
#[derive(Clone, serde::Serialize)]
pub struct MusicState {
    pub is_playing: bool,
    pub is_paused: bool,
    pub volume: f32,
    pub current_track: Option<String>,
}

// ============================================
// Android 版本：使用 rodio 原生播放
// ============================================
#[cfg(target_os = "android")]
pub struct MusicPlayer {
    _stream: OutputStream,
    stream_handle: OutputStreamHandle,
    sink: Arc<Mutex<Option<Sink>>>,
    volume: Arc<Mutex<f32>>,
    current_track: Arc<Mutex<Option<String>>>,
    resource_dir: Arc<Mutex<Option<PathBuf>>>,
}

#[cfg(target_os = "android")]
impl MusicPlayer {
    pub fn new() -> Result<Self, MusicPlayerError> {
        let (stream, stream_handle) = OutputStream::try_default()
            .map_err(|e| MusicPlayerError::StreamError(e.to_string()))?;

        info!("[MusicPlayer] Android: Initialized with rodio");

        Ok(Self {
            _stream: stream,
            stream_handle,
            sink: Arc::new(Mutex::new(None)),
            volume: Arc::new(Mutex::new(0.5)),
            current_track: Arc::new(Mutex::new(None)),
            resource_dir: Arc::new(Mutex::new(None)),
        })
    }

    pub fn set_resource_dir(&self, dir: Option<PathBuf>) {
        if let Ok(mut rd) = self.resource_dir.lock() {
            *rd = dir;
        }
    }

    fn resolve_music_path(&self, source: &str, is_local: bool) -> Result<PathBuf, MusicPlayerError> {
        if is_local {
            let path = PathBuf::from(source);
            if path.exists() {
                return Ok(path);
            }
            return Err(MusicPlayerError::FileError(format!("File not found: {}", source)));
        }

        let mut possible_paths: Vec<PathBuf> = vec![
            PathBuf::from(format!("assets/music/{}", source)),
            PathBuf::from(format!("src-tauri/assets/music/{}", source)),
            PathBuf::from(format!("../assets/music/{}", source)),
        ];

        if let Ok(rd) = self.resource_dir.lock() {
            if let Some(ref resource_dir) = *rd {
                possible_paths.insert(0, resource_dir.join("music").join(source));
            }
        }

        for path in &possible_paths {
            if path.exists() {
                info!("[MusicPlayer] Found music file at: {:?}", path);
                return Ok(path.clone());
            }
        }

        Err(MusicPlayerError::FileError(format!(
            "Music file not found: {}. Tried paths: {:?}",
            source, possible_paths
        )))
    }

    pub fn play(&self, source: &str, is_local: bool) -> Result<(), MusicPlayerError> {
        info!("[MusicPlayer] Android play: source={}, is_local={}", source, is_local);

        self.stop()?;

        let path = self.resolve_music_path(source, is_local)?;
        let file = File::open(&path)
            .map_err(|e| MusicPlayerError::FileError(format!("{}: {:?}", e, path)))?;
        let reader = BufReader::new(file);
        let decoder = Decoder::new(reader)
            .map_err(|e| MusicPlayerError::DecodeError(e.to_string()))?;

        let sink = Sink::try_new(&self.stream_handle)
            .map_err(|e| MusicPlayerError::PlayerError(e.to_string()))?;

        let volume = self.volume.lock().map(|v| *v).unwrap_or(0.5);
        sink.set_volume(volume);
        sink.append(decoder);

        if let Ok(mut s) = self.sink.lock() {
            *s = Some(sink);
        }
        if let Ok(mut ct) = self.current_track.lock() {
            *ct = Some(source.to_string());
        }

        info!("[MusicPlayer] Now playing: {}", source);
        Ok(())
    }

    pub fn pause(&self) -> Result<(), MusicPlayerError> {
        if let Ok(sink_guard) = self.sink.lock() {
            if let Some(ref sink) = *sink_guard {
                sink.pause();
                info!("[MusicPlayer] Paused");
            }
        }
        Ok(())
    }

    pub fn resume(&self) -> Result<(), MusicPlayerError> {
        if let Ok(sink_guard) = self.sink.lock() {
            if let Some(ref sink) = *sink_guard {
                sink.play();
                info!("[MusicPlayer] Resumed");
            }
        }
        Ok(())
    }

    pub fn stop(&self) -> Result<(), MusicPlayerError> {
        if let Ok(mut sink_guard) = self.sink.lock() {
            if let Some(sink) = sink_guard.take() {
                sink.stop();
                info!("[MusicPlayer] Stopped");
            }
        }
        if let Ok(mut ct) = self.current_track.lock() {
            *ct = None;
        }
        Ok(())
    }

    pub fn set_volume(&self, vol: f32) -> Result<(), MusicPlayerError> {
        let vol = vol.clamp(0.0, 1.0);

        if let Ok(mut v) = self.volume.lock() {
            *v = vol;
        }

        if let Ok(sink_guard) = self.sink.lock() {
            if let Some(ref sink) = *sink_guard {
                sink.set_volume(vol);
            }
        }

        info!("[MusicPlayer] Volume set to: {}", vol);
        Ok(())
    }

    pub fn get_state(&self) -> MusicState {
        let (is_playing, is_paused) = if let Ok(sink_guard) = self.sink.lock() {
            if let Some(ref sink) = *sink_guard {
                (!sink.empty() && !sink.is_paused(), sink.is_paused())
            } else {
                (false, false)
            }
        } else {
            (false, false)
        };

        let volume = self.volume.lock().map(|v| *v).unwrap_or(0.5);
        let current_track = self.current_track.lock().ok().and_then(|ct| ct.clone());

        MusicState {
            is_playing,
            is_paused,
            volume,
            current_track,
        }
    }
}

#[cfg(target_os = "android")]
unsafe impl Send for MusicPlayer {}
#[cfg(target_os = "android")]
unsafe impl Sync for MusicPlayer {}

// ============================================
// Windows/其他平台：僅狀態追蹤，實際播放由前端處理
// ============================================
#[cfg(not(target_os = "android"))]
pub struct MusicPlayer {
    volume: Arc<Mutex<f32>>,
    current_track: Arc<Mutex<Option<String>>>,
    is_playing: Arc<Mutex<bool>>,
    is_paused: Arc<Mutex<bool>>,
    resource_dir: Arc<Mutex<Option<PathBuf>>>,
}

#[cfg(not(target_os = "android"))]
impl MusicPlayer {
    pub fn new() -> Result<Self, MusicPlayerError> {
        info!("[MusicPlayer] Windows: Initialized (frontend playback mode)");

        Ok(Self {
            volume: Arc::new(Mutex::new(0.5)),
            current_track: Arc::new(Mutex::new(None)),
            is_playing: Arc::new(Mutex::new(false)),
            is_paused: Arc::new(Mutex::new(false)),
            resource_dir: Arc::new(Mutex::new(None)),
        })
    }

    pub fn set_resource_dir(&self, dir: Option<PathBuf>) {
        if let Ok(mut rd) = self.resource_dir.lock() {
            *rd = dir;
        }
    }

    /// Windows: 不實際播放，只追蹤狀態
    pub fn play(&self, source: &str, _is_local: bool) -> Result<(), MusicPlayerError> {
        info!("[MusicPlayer] Windows: play called (state tracking only): {}", source);

        if let Ok(mut ct) = self.current_track.lock() {
            *ct = Some(source.to_string());
        }
        if let Ok(mut p) = self.is_playing.lock() {
            *p = true;
        }
        if let Ok(mut p) = self.is_paused.lock() {
            *p = false;
        }

        Ok(())
    }

    pub fn pause(&self) -> Result<(), MusicPlayerError> {
        info!("[MusicPlayer] Windows: pause (state tracking only)");
        if let Ok(mut p) = self.is_paused.lock() {
            *p = true;
        }
        Ok(())
    }

    pub fn resume(&self) -> Result<(), MusicPlayerError> {
        info!("[MusicPlayer] Windows: resume (state tracking only)");
        if let Ok(mut p) = self.is_paused.lock() {
            *p = false;
        }
        Ok(())
    }

    pub fn stop(&self) -> Result<(), MusicPlayerError> {
        info!("[MusicPlayer] Windows: stop (state tracking only)");
        if let Ok(mut p) = self.is_playing.lock() {
            *p = false;
        }
        if let Ok(mut p) = self.is_paused.lock() {
            *p = false;
        }
        if let Ok(mut ct) = self.current_track.lock() {
            *ct = None;
        }
        Ok(())
    }

    pub fn set_volume(&self, vol: f32) -> Result<(), MusicPlayerError> {
        let vol = vol.clamp(0.0, 1.0);
        if let Ok(mut v) = self.volume.lock() {
            *v = vol;
        }
        info!("[MusicPlayer] Windows: Volume set to: {}", vol);
        Ok(())
    }

    pub fn get_state(&self) -> MusicState {
        let is_playing = self.is_playing.lock().map(|p| *p).unwrap_or(false);
        let is_paused = self.is_paused.lock().map(|p| *p).unwrap_or(false);
        let volume = self.volume.lock().map(|v| *v).unwrap_or(0.5);
        let current_track = self.current_track.lock().ok().and_then(|ct| ct.clone());

        MusicState {
            is_playing,
            is_paused,
            volume,
            current_track,
        }
    }
}
