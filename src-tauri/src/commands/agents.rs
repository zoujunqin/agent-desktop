use serde::Deserialize;
use tauri::State;

use crate::commands::AppStateInner;
use crate::error::{AppError, AppResult};

#[tauri::command]
pub async fn list_agents(_state: State<'_, AppStateInner>) -> AppResult<serde_json::Value> {
    Err(AppError::Internal("list_agents: Stage C".to_string()))
}

#[tauri::command]
pub async fn get_agent(
    id: String,
    _state: State<'_, AppStateInner>,
) -> AppResult<serde_json::Value> {
    let _ = id;
    Err(AppError::Internal("get_agent: Stage C".to_string()))
}

#[tauri::command]
pub async fn create_agent(
    payload: serde_json::Value,
    _state: State<'_, AppStateInner>,
) -> AppResult<serde_json::Value> {
    let _ = payload;
    Err(AppError::Internal("create_agent: Stage C".to_string()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateAgentRequest {
    pub id: String,
    pub payload: serde_json::Value,
}

#[tauri::command]
pub async fn update_agent(
    req: UpdateAgentRequest,
    _state: State<'_, AppStateInner>,
) -> AppResult<serde_json::Value> {
    let _ = req;
    Err(AppError::Internal("update_agent: Stage C".to_string()))
}

#[tauri::command]
pub async fn delete_agent(
    id: String,
    _state: State<'_, AppStateInner>,
) -> AppResult<()> {
    let _ = id;
    Err(AppError::Internal("delete_agent: Stage C".to_string()))
}
