use serde::{Deserialize, Serialize};

/// 課程結構
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Course {
    pub id: String,
    pub title: String,
    pub description: String,
    pub duration_minutes: u32,
    pub scenes: Vec<Scene>,
}

/// 場景結構
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub id: String,
    pub scene_type: SceneType,
    pub content: Option<String>,      // 講稿文字
    pub duration_seconds: u32,        // 持續時間
    pub music_cue: Option<MusicCue>,  // 音樂提示
}

/// 場景類型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SceneType {
    Narration,    // 講述
    Prompt,       // 提問
    Silence,      // 沉默
    MusicCue,     // 音樂切換
    Breathing,    // 呼吸練習
}

/// 音樂提示
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicCue {
    pub action: MusicAction,
    pub track: Option<String>,
    pub fade_duration_ms: Option<u32>,
}

/// 音樂動作
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MusicAction {
    Play,
    Stop,
    FadeIn,
    FadeOut,
    Switch,
}

/// 課程設定（用戶選擇）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseSettings {
    pub voice_type: VoiceType,
    pub speed: f32,           // 語速 0.5-1.0
    pub music_type: MusicType,
    pub voice_volume: f32,
    pub music_volume: f32,
}

impl Default for CourseSettings {
    fn default() -> Self {
        Self {
            voice_type: VoiceType::Onyx,
            speed: 0.8,
            music_type: MusicType::Ambient,
            voice_volume: 1.0,
            music_volume: 0.5,
        }
    }
}

/// 聲音類型（對應 OpenAI TTS）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VoiceType {
    Onyx,     // 沉穩男聲
    Nova,     // 溫暖女聲
    Alloy,    // 中性
    Shimmer,  // 清亮女聲
    Echo,     // 沉穩
    Fable,    // 英式口音
}

impl VoiceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            VoiceType::Onyx => "onyx",
            VoiceType::Nova => "nova",
            VoiceType::Alloy => "alloy",
            VoiceType::Shimmer => "shimmer",
            VoiceType::Echo => "echo",
            VoiceType::Fable => "fable",
        }
    }
}

/// 音樂類型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MusicType {
    Ambient,   // 氛圍
    Piano,     // 鋼琴
    Nature,    // 自然
}

/// 課程進度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseProgress {
    pub course_id: String,
    pub current_scene_index: usize,
    pub total_scenes: usize,
    pub elapsed_seconds: u32,
    pub total_seconds: u32,
    pub state: PlaybackState,
}

/// 播放狀態
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackState {
    Idle,
    Playing,
    Paused,
    Silence { remaining_seconds: u32 },
    Completed,
}
