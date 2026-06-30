use tauri::State;

use crate::commands::AppStateInner;
use crate::error::{AppError, AppResult};

#[tauri::command]
pub async fn get_settings(_state: State<'_, AppStateInner>) -> AppResult<serde_json::Value> {
    Err(AppError::Internal("get_settings: Stage C".to_string()))
}

#[tauri::command]
pub async fn update_settings(
    payload: serde_json::Value,
    _state: State<'_, AppStateInner>,
) -> AppResult<serde_json::Value> {
    let _ = payload;
    Err(AppError::Internal("update_settings: Stage C".to_string()))
}
