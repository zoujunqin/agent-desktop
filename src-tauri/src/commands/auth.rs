use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::AppStateInner;
use crate::error::{AppError, AppResult};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub user: serde_json::Value,
    pub tokens: crate::services::secrets::TokenPair,
}

#[tauri::command]
pub async fn login(
    req: LoginRequest,
    state: State<'_, AppStateInner>,
) -> AppResult<LoginResponse> {
    let _ = (req, state);
    Err(AppError::Auth("login not yet wired (Stage C)".to_string()))
}

#[tauri::command]
pub async fn logout(state: State<'_, AppStateInner>) -> AppResult<()> {
    state.http.clear_tokens().await
}

#[tauri::command]
pub async fn me() -> AppResult<serde_json::Value> {
    Err(AppError::Auth("me not yet wired (Stage C)".to_string()))
}
