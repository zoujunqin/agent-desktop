# Agent Desktop

A Tauri 2 + React 19 desktop client for the Agent platform.

## Status

Stage A complete: scaffolding only (UI shell + toolchain, no business logic).

Implemented:
- Tauri 2 + Rust shell with strict CSP
- Vite 7 + React 19 + TypeScript strict
- shadcn/ui + Tailwind CSS v4 (CSS-first, no `tailwind.config.js`)
- next-themes (light/dark/system)
- i18next with zh-CN + en
- Biome 2 + lefthook + commitlint

Not yet implemented (later stages):
- Business APIs to Java backend
- Agent CRUD, chat streaming
- Auth, settings sync
- Auto-update, tray, global shortcuts
- Tests, CI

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

Open the Tauri window. The UI shows the current runtime (Tauri or Browser) with theme and language switchers.

## Production Build

```bash
pnpm tauri build
# Output: src-tauri/target/release/bundle/
```

## Tooling

- `pnpm lint` — Biome check
- `pnpm format` — Biome format
- `pnpm typecheck` — TypeScript strict
- `pnpm tauri dev` — Run app with HMR
- `pnpm tauri build` — Production bundle