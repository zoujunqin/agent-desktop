use serde::Deserialize;
use tauri::ipc::Channel;
use tauri::State;

use crate::commands::AppStateInner;
use crate::error::{AppError, AppResult};
use crate::services::sse_relay::{relay_sse, StreamEvent};

#[derive(Debug, Deserialize)]
pub struct ChatStreamRequest {
    pub agent_id: String,
    pub messages: serde_json::Value,
}

#[tauri::command]
pub async fn chat_stream(
    req: ChatStreamRequest,
    channel: Channel<StreamEvent>,
    state: State<'_, AppStateInner>,
) -> AppResult<()> {
    let base = state
        .config_state
        .active_base_url()
        .map_err(|_| AppError::Config("active env has no base URL".to_string()))?;
    let url_str = format!("{}/chat/{}/stream", base, req.agent_id);
    let url: reqwest::Url = url_str
        .parse()
        .map_err(|e| AppError::Config(format!("bad url: {e}")))?;
    relay_sse(&state.http, url, req.messages, channel).await
}
