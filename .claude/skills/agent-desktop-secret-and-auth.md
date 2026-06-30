---
name: agent-desktop-secret-and-auth
description: Use when touching anything security-sensitive — keyring, tokens, login, 401 refresh, password fields, or AppError kinds `auth` / `secrets`. Enforces the spec rule that tokens never leave Rust.
---

# Secrets & auth in Agent Desktop

This is the highest-stakes layer. **Tokens live only in Rust.** The frontend must never see `access_token` or `refresh_token`. Any leak path is a P0 bug.

## When to use

- Adding login / logout / refresh flows.
- Touching `src-tauri/src/services/secrets.rs` (keyring save/load/clear).
- Touching `src-tauri/src/services/http_client.rs` (Bearer injection, 401 refresh).
- Adding any new `AppError::Auth(...)` error path or user-facing auth error UI.
- Reviewing PRs that move credentials across layers.

## When NOT to use this skill

- Implementing model calls → see [rule 01](../rules/01-no-business-logic.md) (out of scope entirely)
- Implementing OAuth flows in the frontend → the frontend **must not** see tokens; do this in Rust
- General IPC work that doesn't touch credentials → see `agent-desktop-add-ipc-command`

## Hard rules (from spec §7.2, §10.4)

1. **No token in the frontend.** Never `setItem('access_token', ...)` in localStorage / IndexedDB. Never put a `tokens` field in a React Query response.
2. **No token in frontend logs.** `console.log` of a Rust response that *might* contain tokens (e.g. debug-printing `LoginResponse`) is a leak. If you need diagnostics, log on the Rust side and use `redact()` first.
3. **No token in URLs.** Don't put tokens in query strings. Java backend shouldn't either, but verify.
4. **No 401-retry on non-idempotent body.** `HttpClient::execute()` consumes `reqwest::Body` on first attempt; rebuild or skip retry for POST/PUT until the body-rebuild logic is implemented.
5. **Refresh tokens are write-once.** Once issued, the only path forward is login again if you lose them. Don't expose refresh to the frontend for "manual retry".

## Keyring — what we store and how

Source of truth: `src-tauri/src/services/secrets.rs`.

| Slot | keyring service | keyring user | Read by | Written by |
|---|---|---|---|---|
| access token | `com.agentdesktop.app` | `access_token` | `HttpClient::current_access_token()` | `HttpClient::set_tokens()` → `save_tokens()` |
| refresh token | `com.agentdesktop.app` | `refresh_token` | `HttpClient::execute()` 401 path | same as above |

- Don't add new slots without strong reason — the keyring contract is two strings, period.
- The integration test (`#[test] fn save_load_clear_roundtrip`) is **gated** behind `AGENT_DESKTOP_KEYRING_TEST=1` because it touches the real OS keychain.
- `keyring 3` features are locked to `apple-native` + `windows-native` in `Cargo.toml`. Linux uses Secret Service via the default — if Linux becomes a target, add `linux-native` (or sync) and document.
- `keyring::Error::NoEntry` is **expected**, not an error. Distinguish from other keyring failures in match arms (see `load_tokens()`).

## 401 refresh — exact mechanics

`HttpClient::execute()` is the only wrapper that retries on 401. Flow:

```
state.http.execute(GET, url, None)
  → send with current Bearer
  → if 200..=299: return
  → if 401:
      read refresh_token from cache
      call (refresh cb)(refresh_token).await -> JoinHandle<AppResult<TokenPair>>
      set_tokens(new_pair)  // updates cache AND keyring
      retry once with new Bearer
      return response regardless of status (status conveyed to caller)
  → if !401 on first try: return response as-is
  → else: any network error → AppError::Network
```

The refresh callback is created in `commands/mod.rs::register()` and is **currently a no-op stub returning `AppError::Auth("refresh not yet wired (Stage C)")`**. Wiring it requires:

1. A real `POST /auth/refresh` endpoint in the Java backend.
2. The new callback that sends the request (not via `HttpClient::execute()` — that's where we got the 401 from; use a one-shot `reqwest::Client::post` to avoid recursion).
3. Update `set_tokens()` on success.

## Login / logout in Rust

`commands/auth.rs`:

- `login(req, state)`: Stage B returns `AppError::Auth("login not yet wired (Stage C)")`. Stage C will:
  1. `POST {base}/auth/login` with `{username, password}`.
  2. Parse `{user, access_token, refresh_token}`.
  3. Call `state.http.set_tokens(TokenPair { access_token, refresh_token })`.
  4. Return `LoginResponse { user, tokens }` — **note**: the `tokens` field is currently in `LoginResponse` for serialization symmetry but **will move out** to a stream-set-only return when Stage C lands; the frontend must never actually receive this field.
  
  For Stage C, change the signature to return only `LoginResponse { user: ... }` (omit tokens), or guard with `#[serde(skip)]`. Do not ship Stage C without that change.

- `logout(state)`: already correctly calls `state.http.clear_tokens()` which removes from keyring.

- `me()`: returns user info via `GET {base}/auth/me` with the current Bearer.

## Frontend rules

- `src/lib/api-client.ts` exports `login(username, password)`, `logout()`, `me()`. None of these carry token data to JS.
- Use TanStack Query for `me()` with `staleTime: 60_000` (or longer). Login is a mutation; on success, invalidate `["me"]`.
- Logout button calls `logout()` then `queryClient.clear()` to drop any cached user data.
- Auth state UI ("Logged in as X") reads `me()` from the cache, never tokens.

## Logging & redaction

`src-tauri/src/error.rs::redact()`:

| Input | Output |
|---|---|
| length < 8 | `***` |
| length ≥ 8 | first 2 + `***` + last 2 |

Any `tracing::*!` call whose field name contains `password` / `token` / `secret` must pass through `redact()`. Don't add new top-level log statements that bypass this — if you must log sensitive data, derive a `Display`/`Debug` impl for the type that calls `redact()` internally.

## New auth flows checklist

When adding e.g. OAuth or SSO:

- [ ] Slot in keyring? (probably no — same `access_token` + `refresh_token` covers most schemes)
- [ ] Refresh callback updated in `commands/mod.rs::register()`?
- [ ] New `AppError::Auth` variant? (extend `Serialize` impl + matching frontend `TauriError.kind`)
- [ ] Login token return path scrubbed of token data?
- [ ] `tracing::info!` with `redact()`?
- [ ] CSP if you redirect through a system browser (`shell:allow-open` — verify present, **not** `shell:allow-execute`)
- [ ] Frontend route for callback if applicable (`/auth/callback`) — keep under TanStack Router file-based
- [ ] Tests: at least one 401-refresh unit test with a mocked transport

## Verification

```bash
pnpm typecheck
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib    # runs config.rs, error.rs tests
# Keyring integration test (real OS keychain; CI may want this skipped)
AGENT_DESKTOP_KEYRING_TEST=1 cargo test --manifest-path src-tauri/Cargo.toml --lib secrets::
```

A grep guard against frontend token leakage:

```bash
# Should return empty:
grep -RIn --include='*.{ts,tsx}' -E '(access|refresh)_token' src/
```

If a hit shows up, it's a leak path needing cleanup.

## Pair with

- [rule 02-tokens-rust-only](../rules/02-tokens-rust-only.md) — the contract
- [rule 05-secret-redaction](../rules/05-secret-redaction.md) — for the log side
- `agent-desktop-add-ipc-command` — for wiring the auth command end-to-end
- `agent-desktop-verify-before-done` — after any auth change, run with `--boot`
