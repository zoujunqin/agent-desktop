---
name: agent-desktop-sse-streaming
description: Use when modifying the LLM chat streaming pipeline — anything touching chat_stream / StreamEvent / Channel / useChat transport / Relay SSE / AI SDK UIMessageStreamPart alignment.
---

# SSE streaming in Agent Desktop

LLM streaming crosses three layers and must stay in sync across all of them:

```
Java POST /chat/{agentId}/stream (text/event-stream)
  → Rust sse_relay::relay_sse() (reqwest-eventsource)
  → Channel<StreamEvent>   (one in, many out, ordered)
  → React custom transport for AI SDK useChat
  → <Message> components in src/routes/chat/$conversationId.tsx (future)
```

If you touch one layer without the others, the event tag names drift and the UI stops updating.

## When to use

- Adding/removing/renaming any `StreamEvent` variant (Rust).
- Changing the AI SDK transport (frontend).
- Wiring a new SSE endpoint through `commands/chat.rs`.
- Debugging "messages not appearing in UI" or "stream dies mid-response".

## When NOT to use this skill

- Non-streaming IPC commands → see `agent-desktop-add-ipc-command`
- Adding a regular HTTP `GET /foo` endpoint → see `agent-desktop-add-ipc-command`
- Implementing model-calling logic → stop and check [rule 01](../rules/01-no-business-logic.md)

## The contract you must preserve

### Rust side

`src-tauri/src/services/sse_relay.rs` defines:

```rust
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum StreamEvent {
    #[serde(rename = "text-delta")]      TextDelta { delta: String },
    #[serde(rename = "reasoning-delta")] ReasoningDelta { delta: String },
    #[serde(rename = "tool-call")]       ToolCall { id, name, args },
    #[serde(rename = "tool-result")]     ToolResult { id, result },
    #[serde(rename = "error")]           Error { message },
    #[serde(rename = "finish")]          Finish { reason },
}
```

Tag names **must** stay exactly: `text-delta`, `reasoning-delta`, `tool-call`, `tool-result`, `error`, `finish`. The Java backend emits these as JSON `{ "type": "...", ... }`. `parse_event_payload` is a 1:1 mapper — unknown types drop with a debug log (forward compat).

### Frontend side

The AI SDK `useChat` transport wraps a `Channel<StreamEvent>` and emits events with the same tag names. **Every change to `StreamEvent` requires a parallel change to the transport's switch statement.** Also pin the AI SDK version in `package.json` so the wire format doesn't drift upstream.

### Channel semantics

- `Channel<StreamEvent>` is created in JS, passed **into** the command as `channel: Channel<StreamEvent>`. Tauri's runtime takes ownership and forwards events back through it.
- Channel delivery is best-effort: a closed channel produces `isClosed` errors on `channel.send()`. We deliberately `let _ = channel.send(...)` and let upstream reconnection (not yet wired) recover.
- Always end the stream with `StreamEvent::Finish { reason: "end" }` on clean close, or `StreamEvent::Error { message }` before returning `Err(AppError::StreamInterrupted)`.

## Adding a new event type — full checklist

1. **Rust**: add the variant in `services/sse_relay.rs::StreamEvent` with explicit `#[serde(rename = "kebab-name")]` and matching payload struct fields. Add a `match` arm in `parse_event_payload`.
2. **Rust**: if the event needs a request field (e.g. new metadata), extend `ChatStreamRequest` in `commands/chat.rs` and `ChatStream` API client method.
3. **Frontend**: extend the AI SDK transport's `case "kebab-name":` to map to the corresponding `UIMessageStreamPart`.
4. **Tests**: add a `parse_event_payload` test (a JSON string → expected `StreamEvent`) in `sse_relay.rs`'s `#[cfg(test)] mod tests`.
5. **Frontend type**: if there's a counterpart TypeScript union, keep names aligned (camelCase on JS side, kebab-case on wire — Rust's `rename_all = "kebab-case"` handles translation).
6. **Verify**: `cargo test --manifest-path src-tauri/Cargo.toml --lib` + `pnpm typecheck`. End-to-end requires Java backend up — at minimum, fake the JSON in a unit test.

## Debugging playbook

| Symptom | Likely cause |
|---|---|
| Stream opens then immediately `finish`es | Java returned non-2xx; check Rust logs (`tracing::info!`) for status. `sse_relay` currently passes body through with `Accept: text/event-stream` — backend may not flush correctly. |
| `text-delta` events stop mid-response | `EventSource` connection dropped. Look for `sse error:` in logs with `AppError::StreamInterrupted`. Backend likely closed unexpectedly. (No auto-reconnect yet — Stage C+) |
| UI doesn't update at all | Tag mismatch. Inspect a Rust-emitted event JSON (add `tracing::debug!` in `parse_event_payload`) and confirm the frontend transport's switch arms use the same strings. |
| `unknown event type` debug spam | Backend emitting a new tag not yet known. Decide: add it, or just let it drop (current behavior is silent unless RUST_LOG=debug). |

## Don't

- Don't put SSE endpoints in `services/http_client.rs`. SSE bypasses the 401-retry wrapper on purpose (`reqwest-eventsource` holds the stream open); chat auth is plumbed separately if/when needed.
- Don't `serde_json::to_value(&StreamEvent)` for testing — use `serde_json::to_value` on a constructed enum and assert the tag matches the kebab-string.
- Don't add a new `StreamEvent` variant without checking the AI SDK `UIMessageStreamPart` shape; names must align or the UI silently ignores them.
- Don't suppress `tracing::warn!` on non-JSON events — keep the observability for backend drift.

## Related files

- `src-tauri/src/services/sse_relay.rs` — Rust relay + parser
- `src-tauri/src/commands/chat.rs` — `chat_stream` command
- `src/lib/api-client.ts` — `chatStream` frontend export
- `src/shared/events/` (future) — zod schemas mirroring `StreamEvent`
- `src/features/chat/` (future) — transport + `useChat` integration

## Pair with

- [rule 03-ipc-architecture](../rules/03-ipc-architecture.md) — the 5-layer contract
- [rule 06-verification-required](../rules/06-verification-required.md) — before declaring done
- `agent-desktop-add-ipc-command` — for the command wrapper around the relay
- `agent-desktop-verify-before-done` — especially when adding new `StreamEvent` variants (parser test required)
