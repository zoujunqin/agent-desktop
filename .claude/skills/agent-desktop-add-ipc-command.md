---
name: agent-desktop-add-ipc-command
description: Use when adding or replacing any Tauri command (auth/agents/chat/settings/system) in agent-desktop — guides the layered wiring from Rust #[tauri::command] through HttpClient to the typed frontend api-client export, plus capability and unit-test updates.
---

# Add a new Tauri IPC command

The whole stack is layered: React → `lib/api-client.ts` → `lib/tauri-bridge.ts#call<T>` → `commands/*.rs` → `services/http_client.rs` → Java backend. Adding a command touches **all five layers** plus `lib.rs` registration, often a `AppError` variant, and sometimes a unit test. This skill prevents missing any of them.

## When NOT to use this skill

- Pure frontend work that doesn't cross the IPC boundary → just write React
- New business logic in Java (that goes in the Java repo, not here) → stop and check [rule 01](../rules/01-no-business-logic.md)
- Modifying an existing command's body but not adding a new one → this skill is overkill; edit the file directly
- Adding an SSE-only event type (`StreamEvent` variant) → see `agent-desktop-sse-streaming` instead
- Adding a Tauri 2 plugin → see `agent-desktop-tauri-plugin` instead

## Step-by-step checklist

### 1. Pick the layer touch points

Decide where in the command tree the work belongs:

| Domain | Rust file | Frontend export prefix | Ok to use HttpClient? |
|---|---|---|---|
| auth | `src-tauri/src/commands/auth.rs` | `login`/`logout`/`me` | needs token write/clear |
| agents | `src-tauri/src/commands/agents.rs` | `listAgents`/`getAgent`/... | yes |
| chat (SSE) | `src-tauri/src/commands/chat.rs` | `chatStream` | special — see §6 |
| settings | `src-tauri/src/commands/settings.rs` | `getSettings`/`updateSettings` | yes |
| system | `src-tauri/src/commands/system.rs` | `appVersion`/`getActiveEnv`/... | no (local-only) |

### 2. Add the Rust command

In the right `commands/<domain>.rs`:

- Define a `#[derive(Deserialize)]` request struct for non-trivial payloads (single primitives can be inline args).
- Define a `#[derive(Serialize)]` response struct for non-trivial responses; for trivial JSON, `serde_json::Value` is fine (see existing stubs).
- Signature: `pub async fn my_command(req: MyRequest, state: State<'_, AppStateInner>) -> AppResult<MyResponse>`.
- Construct URL with `state.config_state.active_base_url()?` + path → parse via `reqwest::Url::parse`.
- Call `state.http.execute(Method::GET, url, None)` (GET-only for now) or build a request that performs POST/PUT.
- Map errors with `AppError` variants. **Never** `.unwrap()` on user input.
- If the command mutates tokens → call `state.http.set_tokens(...)` on success, `state.http.clear_tokens()` on logout.

### 3. Register the command

In `src-tauri/src/commands/mod.rs`, the `register()` function has one big `tauri::generate_handler![...]` macro. Add your new function name to the list (alphabetical order with domain siblings).

### 4. Extend AppError only if truly needed

`AppError` already covers `Network`/`Auth`/`StreamInterrupted`/`Secrets`/`Config`/`Internal`. Add a variant only when the existing taxonomy doesn't fit. Each new variant requires:
- An `#[error("...")]` line
- A `kind` string in the `Serialize` impl
- A `redact()` test if the error message can contain sensitive data (it shouldn't)

### 5. Add a unit test when meaningful

Pure logic (env resolution, request building, response parsing) gets a `#[cfg(test)] mod tests`. Example patterns:
- `config.rs` tests with `ConfigState::new(...)`
- `error.rs` tests for `redact()` and `Serialize`
- `secrets.rs` test for save/load/clear (gated on `AGENT_DESKTOP_KEYRING_TEST=1`)

Skip tests for trivial fetch-and-return commands.

### 6. Wire the frontend export

In `src/lib/api-client.ts`:

```ts
export const myCommand = (req: MyRequest): Promise<MyResponse> =>
  call<MyResponse>("my_command", { req });
```

Notes:
- Function names are **camelCase**, Tauri command names are **snake_case**.
- Wrap args in `{ req: ... }` when the Rust signature expects a `#[derive(Deserialize)]` request struct (consistent with `login({ req: { username, password } })`).
- `MyRequest`/`MyResponse` types live in `src/shared/api/<domain>.ts` once that directory exists; until then, declare inline above the export.

### 7. Consume from React with TanStack Query

In the relevant `src/routes/<page>.tsx` (or feature), use:

```ts
const query = useQuery({
  queryKey: ["myCommand", args],
  queryFn: () => myCommand(args),
});
```

For mutations, use `useMutation`. Set sensible `staleTime` and `retry` overrides only when the default doesn't fit.

### 8. Capability / CSP review

For **non-streaming** commands, no capability change needed (commands don't appear in `capabilities/default.json`). For SSE (`chat_stream`):
- The `Channel<StreamEvent>` is created in React and passed as an arg — no permission entry needed.

If your command uses a Tauri 2 plugin (`fs`, `dialog`, etc.) you actually didn't need — use `HttpClient` + a Java backend endpoint instead (spec §10.1 prefers Rust-mediated HTTP).

### 9. Verify

Must run all of:

```bash
pnpm typecheck           # strict + noUncheckedIndexedAccess
pnpm lint                # biome check
cargo check --manifest-path src-tauri/Cargo.toml
```

If you can, boot `pnpm tauri dev` and exercise the command end-to-end (e.g., extend `src/routes/health.tsx` with a card or add a temporary route).

## Common pitfalls

1. **Forgetting `lib.rs`/registration**: A new command that compiles but isn't in `tauri::generate_handler![...]` will silently never fire — invoke from frontend returns `NoSuchCommand`.
2. **Wrong arg shape**: If Rust expects `req: MyRequest`, frontend must pass `{ req: {...} }`. Otherwise serde deserializes to a unit struct silently.
3. **401 loop**: If your command goes through `HttpClient::execute()` with an empty refresh_token cache and the backend returns 401, you get `AppError::Auth("401 received but no refresh_token in cache")`. Make sure the user is logged in first, or short-circuit with a clearer error.
4. **Body in non-idempotent command**: `HttpClient::execute()` consumes `reqwest::Body` on first attempt; retries can't reconstruct it. Don't pass `Some(body)` to POST until the body-rebuild-on-retry logic is implemented (Stage C+).
5. **URL parsing**: Construct URLs with `format!("{}/path", base)` then `url.parse().map_err(|e| AppError::Config(...))` — never `.expect()`.
6. **Missing kind mapping**: If you add a new `AppError` variant, the frontend `TauriError.kind` will be `"unknown"` — surface this in user-facing UX accordingly.

## Done when

- All files touched compile under `pnpm typecheck` + `cargo check`.
- The command name appears in `tauri::generate_handler![...]`.
- The frontend export matches the Rust signature 1:1 (function name, arg shape, return type).
- Tests added where pure logic exists.
- Verified end-to-end in `pnpm tauri dev` if the change is user-visible.

## Pair with

- [rule 03-ipc-architecture](../rules/03-ipc-architecture.md) — the 5-layer contract
- [rule 02-tokens-rust-only](../rules/02-tokens-rust-only.md) — if the command touches auth
- [rule 04-stage-boundary](../rules/04-stage-boundary.md) — if replacing a Stage C stub
- [rule 06-verification-required](../rules/06-verification-required.md) — before declaring done
- `agent-desktop-verify-before-done` — run after wiring
