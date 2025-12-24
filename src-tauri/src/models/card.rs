use serde::{Deserialize, Serialize};

/// 反思卡片（課後收斂）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReflectionCard {
    pub id: Option<i64>,
    pub insight: String,           // 一句洞察
    pub action: String,            // 最小行動
    pub action_completed: bool,    // 行動是否完成
    pub immersion_score: u8,       // 沉浸度 1-5
    pub emotion_score: u8,         // 情緒 1-5
    pub course_id: String,
    pub created_at: Option<String>,
}

impl ReflectionCard {
    pub fn new(
        insight: String,
        action: String,
        immersion_score: u8,
        emotion_score: u8,
        course_id: String,
    ) -> Self {
        Self {
            id: None,
            insight,
            action,
            action_completed: false,
            immersion_score: immersion_score.clamp(1, 5),
            emotion_score: emotion_score.clamp(1, 5),
            course_id,
            created_at: None,
        }
    }
}

/// 創建卡片的請求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCardRequest {
    pub insight: String,
    pub action: String,
    pub immersion_score: u8,
    pub emotion_score: u8,
    pub course_id: String,
}

/// 卡片列表項目（用於卡片牆顯示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardListItem {
    pub id: i64,
    pub insight: String,
    pub action: String,
    pub action_completed: bool,
    pub immersion_score: u8,
    pub emotion_score: u8,
    pub course_id: String,
    pub created_at: String,  // ISO 8601 格式字串
}
