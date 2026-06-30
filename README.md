# Agent Desktop

A Tauri 2 + React 19 desktop client for the Agent platform.

## Status

**Stage B complete:** native capabilities + Rust services + IPC bridge.

On top of Stage A:
- Tauri 2 plugins: updater, autostart, global-shortcut, tray-icon, notification, log, window-state, os, shell, single-instance
- Rust services: keyring secrets, HTTP client with 401 auto-refresh, SSE relay, AppConfig with env hot-swap
- Tauri commands: 14 across auth/agents/chat/settings/system (business stubs, IPC surface ready for Stage C)
- Frontend: TanStack Router + TanStack Query, typed tauri-bridge, api-client
- /health page: verifies IPC end-to-end (calls `app_version` + `get_active_env`)
- Tray menu (Show / Quit), global shortcut Ctrl+Shift+P, window-state persistence, single-instance

Not yet implemented (later stages):
- Business APIs to Java backend (Stage C)
- Agent CRUD, chat streaming UI (Stage C)
- Auth UI flow, settings sync UI (Stage C)
- Auto-update signature with real public key (Stage D)
- Tests (unit + E2E), CI (Stage D)

See `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` for the full design.

## Requirements

- Node >= 20.19
- pnpm >= 9 (via corepack)
- Rust stable (for Tauri)

## Development

```bash
corepack enable
pnpm install
pnpm tauri dev
```

Open the Tauri window. The home page redirects to `/health`, which displays:
- App version (from `app_version` Tauri command)
- Active env (from `get_active_env` Tauri command)

This verifies end-to-end IPC: React → Tauri command → Rust handler → return value.

## Production Build

```bash
pnpm tauri build
# Output: src-tauri/target/release/bundle/{msi,nsis}/
```

## Tooling

- `pnpm lint` — Biome check
- `pnpm format` — Biome format
- `pnpm typecheck` — TypeScript strict
- `pnpm tauri dev` — Run app with HMR
- `pnpm tauri build` — Production bundle
- `cargo test --manifest-path src-tauri/Cargo.toml --lib` — Run Rust unit tests
