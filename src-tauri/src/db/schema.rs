/// 資料庫初始化 SQL
pub const INIT_SQL: &str = r#"
-- 反思卡片表
CREATE TABLE IF NOT EXISTS reflection_cards (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    insight TEXT NOT NULL,
    action TEXT NOT NULL,
    action_completed BOOLEAN DEFAULT FALSE,
    immersion_score INTEGER CHECK(immersion_score BETWEEN 1 AND 5),
    emotion_score INTEGER CHECK(emotion_score BETWEEN 1 AND 5),
    course_id TEXT NOT NULL,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- 索引：按日期查詢
CREATE INDEX IF NOT EXISTS idx_cards_date ON reflection_cards(created_at);

-- 索引：按課程查詢
CREATE INDEX IF NOT EXISTS idx_cards_course ON reflection_cards(course_id);

-- 用戶設定表（可選，用於保存偏好）
CREATE TABLE IF NOT EXISTS user_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),  -- 只有一行
    voice_type TEXT DEFAULT 'gentle_female',
    pace TEXT DEFAULT 'medium',
    music_type TEXT DEFAULT 'ambient',
    voice_volume REAL DEFAULT 1.0,
    music_volume REAL DEFAULT 0.5,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- 插入預設設定（如果不存在）
INSERT OR IGNORE INTO user_settings (id) VALUES (1);
"#;
