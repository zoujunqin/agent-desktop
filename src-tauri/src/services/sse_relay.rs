use futures::StreamExt;
use reqwest_eventsource::{Event, EventSource};
use serde::Serialize;
use tauri::ipc::Channel;

use crate::error::{AppError, AppResult};
use crate::services::http_client::HttpClient;

/// Stream events emitted to the frontend. Tagged enum mirroring the AI SDK
/// UIMessageStreamPart shape (kebab-case tag names). The frontend wraps this
/// in a custom useChat transport.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum StreamEvent {
    #[serde(rename = "text-delta")]
    TextDelta { delta: String },
    #[serde(rename = "reasoning-delta")]
    ReasoningDelta { delta: String },
    #[serde(rename = "tool-call")]
    ToolCall {
        id: String,
        name: String,
        args: serde_json::Value,
    },
    #[serde(rename = "tool-result")]
    ToolResult {
        id: String,
        result: serde_json::Value,
    },
    #[serde(rename = "error")]
    Error { message: String },
    #[serde(rename = "finish")]
    Finish { reason: String },
}

/// Open an SSE POST to `url` with the given JSON body. Convert each event
/// into a StreamEvent and forward through the Tauri Channel. Send a final
/// `Finish` when the upstream closes cleanly.
pub async fn relay_sse(
    client: &HttpClient,
    url: reqwest::Url,
    body: serde_json::Value,
    channel: Channel<StreamEvent>,
) -> AppResult<()> {
    let req = client
        .inner()
        .post(url)
        .header("Accept", "text/event-stream")
        .json(&body);

    let mut es = EventSource::new(req).map_err(|e| AppError::Internal(e.to_string()))?;

    while let Some(event) = es.next().await {
        match event {
            Ok(Event::Open) => tracing::debug!("sse: connection opened"),
            Ok(Event::Message(msg)) => {
                if let Some(ev) = parse_event_payload(&msg.data) {
                    let _ = channel.send(ev);
                }
            }
            Err(err) => {
                let _ = channel.send(StreamEvent::Error {
                    message: format!("sse error: {err}"),
                });
                return Err(AppError::StreamInterrupted);
            }
        }
    }

    let _ = channel.send(StreamEvent::Finish {
        reason: "end".to_string(),
    });
    Ok(())
}

/// Parse a raw SSE data payload into a StreamEvent. The Java backend emits
/// a JSON object with a `type` field; we map it 1:1. Unknown types are
/// logged at debug and dropped (forward-compat for backend additions).
fn parse_event_payload(raw: &str) -> Option<StreamEvent> {
    let value: serde_json::Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!("sse: dropping non-JSON event: {e}");
            return None;
        }
    };
    let event_type = value.get("type")?.as_str()?;
    let obj = value.as_object()?;

    match event_type {
        "text-delta" => Some(StreamEvent::TextDelta {
            delta: obj.get("delta")?.as_str()?.to_string(),
        }),
        "reasoning-delta" => Some(StreamEvent::ReasoningDelta {
            delta: obj.get("delta")?.as_str()?.to_string(),
        }),
        "tool-call" => Some(StreamEvent::ToolCall {
            id: obj.get("id")?.as_str()?.to_string(),
            name: obj.get("name")?.as_str()?.to_string(),
            args: obj.get("args").cloned().unwrap_or(serde_json::Value::Null),
        }),
        "tool-result" => Some(StreamEvent::ToolResult {
            id: obj.get("id")?.as_str()?.to_string(),
            result: obj.get("result").cloned().unwrap_or(serde_json::Value::Null),
        }),
        "error" => Some(StreamEvent::Error {
            message: obj.get("message")?.as_str()?.to_string(),
        }),
        "finish" => Some(StreamEvent::Finish {
            reason: obj.get("reason")?.as_str()?.to_string(),
        }),
        other => {
            tracing::debug!("sse: dropping unknown event type: {other}");
            None
        }
    }
}
