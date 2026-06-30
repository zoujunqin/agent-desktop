use tauri::State;

use crate::commands::AppStateInner;
use crate::config::Environment;
use crate::error::{AppError, AppResult};

#[tauri::command]
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
pub fn get_active_env(state: State<'_, AppStateInner>) -> String {
    state.config_state.active_env().as_str().to_string()
}

#[tauri::command]
pub fn switch_environment(env: String, state: State<'_, AppStateInner>) -> AppResult<()> {
    let parsed = match env.as_str() {
        "dev" => Environment::Dev,
        "staging" => Environment::Staging,
        "prod" => Environment::Prod,
        other => return Err(AppError::Config(format!("unknown env: {other}"))),
    };
    state.config_state.switch_env(parsed)
}
