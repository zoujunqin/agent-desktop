use std::sync::Arc;

use tauri::Builder;

use crate::config::ConfigState;
use crate::services::http_client::{HttpClient, RefreshCallback};
use crate::AppConfig;

pub mod agents;
pub mod auth;
pub mod chat;
pub mod settings;
pub mod system;

pub struct AppStateInner {
    pub http: HttpClient,
    pub config_state: Arc<ConfigState>,
}

/// Register managed state and all 14 Tauri commands on the builder.
pub fn register<R: tauri::Runtime>(builder: Builder<R>) -> Builder<R> {
    let refresh: RefreshCallback = Arc::new(|_refresh_token| {
        // Stage B: refresh is a no-op returning an error. Stage C will wire
        // this to POST /auth/refresh and call set_tokens on the cached client.
        tokio::spawn(async {
            Err(crate::AppError::Auth(
                "refresh not yet wired (Stage C)".to_string(),
            ))
        })
    });

    let http = HttpClient::new(refresh).expect("failed to build HttpClient");
    let config_state = Arc::new(ConfigState::new(AppConfig::default()));

    builder
        .manage(AppStateInner { http, config_state })
        .invoke_handler(tauri::generate_handler![
            auth::login,
            auth::logout,
            auth::me,
            agents::list_agents,
            agents::get_agent,
            agents::create_agent,
            agents::update_agent,
            agents::delete_agent,
            chat::chat_stream,
            settings::get_settings,
            settings::update_settings,
            system::app_version,
            system::get_active_env,
            system::switch_environment,
        ])
}
