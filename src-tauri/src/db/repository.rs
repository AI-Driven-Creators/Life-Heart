use rusqlite::{Connection, params, Result as SqliteResult};
use std::path::Path;
use std::sync::Mutex;

use crate::models::{CardListItem, CreateCardRequest};
use super::schema::INIT_SQL;

/// 資料庫管理器
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// 建立新的資料庫連接
    pub fn new<P: AsRef<Path>>(path: P) -> SqliteResult<Self> {
        let conn = Connection::open(path)?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.initialize()?;
        Ok(db)
    }

    /// 使用內存資料庫（測試用）
    pub fn in_memory() -> SqliteResult<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.initialize()?;
        Ok(db)
    }

    /// 初始化資料庫結構
    fn initialize(&self) -> SqliteResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(INIT_SQL)?;
        Ok(())
    }

    /// 保存反思卡片
    pub fn save_card(&self, request: &CreateCardRequest) -> SqliteResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO reflection_cards (insight, action, immersion_score, emotion_score, course_id)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                request.insight,
                request.action,
                request.immersion_score,
                request.emotion_score,
                request.course_id,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// 獲取所有卡片（按日期降序）
    pub fn get_all_cards(&self) -> SqliteResult<Vec<CardListItem>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, insight, action, action_completed, immersion_score, emotion_score, course_id, created_at
             FROM reflection_cards
             ORDER BY created_at DESC"
        )?;

        let cards = stmt.query_map([], |row| {
            Ok(CardListItem {
                id: row.get(0)?,
                insight: row.get(1)?,
                action: row.get(2)?,
                action_completed: row.get(3)?,
                immersion_score: row.get(4)?,
                emotion_score: row.get(5)?,
                course_id: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?;

        cards.collect()
    }

    /// 獲取單張卡片
    pub fn get_card(&self, id: i64) -> SqliteResult<Option<CardListItem>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, insight, action, action_completed, immersion_score, emotion_score, course_id, created_at
             FROM reflection_cards
             WHERE id = ?1"
        )?;

        let mut rows = stmt.query(params![id])?;

        if let Some(row) = rows.next()? {
            Ok(Some(CardListItem {
                id: row.get(0)?,
                insight: row.get(1)?,
                action: row.get(2)?,
                action_completed: row.get(3)?,
                immersion_score: row.get(4)?,
                emotion_score: row.get(5)?,
                course_id: row.get(6)?,
                created_at: row.get(7)?,
            }))
        } else {
            Ok(None)
        }
    }

    /// 切換行動完成狀態
    pub fn toggle_action_completed(&self, id: i64) -> SqliteResult<bool> {
        let conn = self.conn.lock().unwrap();

        // 獲取當前狀態
        let current: bool = conn.query_row(
            "SELECT action_completed FROM reflection_cards WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )?;

        // 切換狀態
        let new_state = !current;
        conn.execute(
            "UPDATE reflection_cards SET action_completed = ?1 WHERE id = ?2",
            params![new_state, id],
        )?;

        Ok(new_state)
    }

    /// 更新卡片
    pub fn update_card(&self, id: i64, insight: &str, action: &str) -> SqliteResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE reflection_cards SET insight = ?1, action = ?2 WHERE id = ?3",
            params![insight, action, id],
        )?;
        Ok(())
    }

    /// 刪除卡片
    pub fn delete_card(&self, id: i64) -> SqliteResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM reflection_cards WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// 獲取指定日期範圍的卡片
    pub fn get_cards_by_date_range(&self, start: &str, end: &str) -> SqliteResult<Vec<CardListItem>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, insight, action, action_completed, immersion_score, emotion_score, course_id, created_at
             FROM reflection_cards
             WHERE created_at BETWEEN ?1 AND ?2
             ORDER BY created_at DESC"
        )?;

        let cards = stmt.query_map(params![start, end], |row| {
            Ok(CardListItem {
                id: row.get(0)?,
                insight: row.get(1)?,
                action: row.get(2)?,
                action_completed: row.get(3)?,
                immersion_score: row.get(4)?,
                emotion_score: row.get(5)?,
                course_id: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?;

        cards.collect()
    }
}
