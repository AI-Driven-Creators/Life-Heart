use tauri::State;
use crate::AppState;
use crate::models::{CardListItem, CreateCardRequest};

/// 保存反思卡片
#[tauri::command]
pub async fn save_card(request: CreateCardRequest, state: State<'_, AppState>) -> Result<i64, String> {
    state.database.save_card(&request)
        .map_err(|e| e.to_string())
}

/// 獲取所有卡片
#[tauri::command]
pub async fn get_cards(state: State<'_, AppState>) -> Result<Vec<CardListItem>, String> {
    state.database.get_all_cards()
        .map_err(|e| e.to_string())
}

/// 獲取單張卡片
#[tauri::command]
pub async fn get_card(id: i64, state: State<'_, AppState>) -> Result<Option<CardListItem>, String> {
    state.database.get_card(id)
        .map_err(|e| e.to_string())
}

/// 切換行動完成狀態
#[tauri::command]
pub async fn toggle_action_completed(id: i64, state: State<'_, AppState>) -> Result<bool, String> {
    state.database.toggle_action_completed(id)
        .map_err(|e| e.to_string())
}

/// 更新卡片
#[tauri::command]
pub async fn update_card(id: i64, insight: String, action: String, state: State<'_, AppState>) -> Result<(), String> {
    state.database.update_card(id, &insight, &action)
        .map_err(|e| e.to_string())
}

/// 刪除卡片
#[tauri::command]
pub async fn delete_card(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    state.database.delete_card(id)
        .map_err(|e| e.to_string())
}

/// 獲取指定日期範圍的卡片
#[tauri::command]
pub async fn get_cards_by_date_range(
    start: String,
    end: String,
    state: State<'_, AppState>,
) -> Result<Vec<CardListItem>, String> {
    state.database.get_cards_by_date_range(&start, &end)
        .map_err(|e| e.to_string())
}
