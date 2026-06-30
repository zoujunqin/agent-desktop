---
name: agent-desktop-tauri-plugin
description: Use when adding or modifying a Tauri 2 official plugin (updater / autostart / global-shortcut / tray-icon / notification / log / window-state / os / shell) — covers the four places that must change together: Cargo.toml, tauri.conf.json, capabilities/default.json, and lib.rs plugin().init() call.
---

# Add or modify a Tauri 2 official plugin in Agent Desktop

The 9 plugins (updater, autostart, global-shortcut, tray-icon, notification, log, window-state, os, shell) all follow the same wiring pattern. Missing any of the four touch points will either fail to compile, fail the capability check, or silently no-op.

## When NOT to use this skill

- Adding a non-Tauri npm dependency → just edit `package.json`
- Changing a `#[tauri::command]` (it's an IPC command) → see `agent-desktop-add-ipc-command`
- Adding a new **IPC command** that talks to a backend → see `agent-desktop-add-ipc-command`
- Modifying CSP for a plugin that needs external access → skill applies, but check [rule 03 §CSP配合](../rules/03-ipc-architecture.md) first

## The four places that must change together

Every plugin touches these files in lockstep. Spec out all four *before* editing:

| # | File | Change |
|---|---|---|
| 1 | `src-tauri/Cargo.toml` | Add `tauri-plugin-X = "2"` under `[dependencies]` |
| 2 | `src-tauri/tauri.conf.json` | Add `plugins.X = { ... }` block if config needed (updater does; window-state does not) |
| 3 | `src-tauri/capabilities/default.json` | Add permissions: `"X:default"`, plus any explicit `X:allow-*` you need |
| 4 | `src-tauri/src/lib.rs` | Insert `.plugin(X::init(...))` into the `tauri::Builder::default()` chain |

Plugin init order matters when inter-plugin events bubble up — current `lib.rs` order is `window-state → autostart → single-instance → log → os → shell → notification → global-shortcut → updater → register(commands) → setup(tray + shortcut)`. Match that ordering convention unless there's a stated reason.

## Capability permission discovery

Tauri 2 plugin permission names follow `<plugin>:<allow-*>` pattern. When in doubt:

```bash
# Look up available permissions for an installed plugin
cargo doc --manifest-path src-tauri/Cargo.toml --no-deps --open
# Then check src-tauri/gen/schemas/<plugin>-schema.json for the full list
```

Per spec §10.1 **blacklist**, never add:
- `shell:allow-execute`
- `shell:allow-kill`
- `notification:allow-request-permission` (Windows-only deployment currently)
- `fs:default` (don't introduce `fs` plugin — use Java backend instead)

## Existing config to keep stable

```jsonc
// tauri.conf.json — already locked
"plugins": {
  "updater": {
    "endpoints": ["https://releases.example.com/agent-desktop/{{target}}/{{arch}}/{{current_version}}"],
    "pubkey": "PLACEHOLDER_REPLACE_WITH_REAL_PUBLIC_KEY",
    "windows": { "installMode": "passive" }
  }
}
```

`<PUBKEY>` is intentionally a placeholder — Stage D replaces it with the real release public key. Don't generate keys yourself; the Java/dist infra team owns this.

## CSP — the often-missed fifth touch point

If your plugin emits code that talks to external services (updater fetches releases, autostart may call home depending on platform, etc.), verify CSP in `tauri.conf.json` doesn't accidentally block it. Update base before binding:

```jsonc
"security": {
  "csp": "default-src 'self'; img-src 'self' data: https:; style-src 'self' 'unsafe-inline'; script-src 'self'"
}
```

Add the new external origin (or `connect-src https:`) only after explicit spec/approval.

## Usage from Rust (within a command or service)

For most plugins, you grab a handle from the AppHandle via the plugin's accessor:

```rust
let app = app_handle.clone();
// updater
let updater = app.updater();
// autostart
let auto = app.autolaunch();
```

If wiring from a command's `State<'_, AppStateInner>` you may need to thread the AppHandle into `AppStateInner`. Don't try to get AppHandle from `State` directly — use `app.updater()` etc. via `Manager` trait.

## Usage from React (frontend)

Two patterns:

1. **Via a Rust command** (preferred for security): expose the plugin's action as a `#[tauri::command]`, call it from `src/lib/api-client.ts`. The frontend never sees plugin-specific imports.
2. **Direct via plugin JS package** (only when no Rust-side intervention is needed and the plugin ships its own JS — most do): import the plugin's official JS package (e.g. `@tauri-apps/plugin-autostart`) and call directly. **Watch capability permissions** — the JS path uses the same permission set.

The first pattern matches the IPC architecture in §4.1 of CLAUDE.md and should be the default.

## Common pitfalls

1. **Capability without init** (or vice versa) → runtime fails with `plugin not initialized` / `permission X:allow-Y not found`.
2. **Mismatched plugin version** — `tauri-plugin-X = "2"` must match the Tauri 2 runtime. Don't pin to `"2.0"` exactly; let it float to the latest 2.x.
3. **Tray icon resource path** — the `tauri.conf.json` `bundle.icon` array must include all five required names (`32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.icns`, `icon.ico`) — otherwise `TrayIconBuilder` fails on macOS/Windows bundling.
4. **`send_notification` requires payload matches `NotificationBuilder`** — for `notification:default`, only the high-level `notify` permission is allowed. Don't try `request-permission` from JS without `notification:allow-request-permission`.
5. **Global shortcut conflict** — registering `CmdOrCtrl+Shift+P` was chosen because it's rarely used. If you change this, also update the README "Tray menu / Global shortcut Ctrl+Shift+P" line.

## Smoke test for new plugins

```bash
# 1. Rust compiles
cargo check --manifest-path src-tauri/Cargo.toml

# 2. Capability schema validates
cargo build --manifest-path src-tauri/Cargo.toml

# 3. App launches (window opens)
pnpm tauri dev
# Verify: tray icon appears (Windows system tray), shortcut registers (try the binding), no permission errors in console
```

If anything fails, the canonical tool is `cargo build --manifest-path src-tauri/Cargo.toml` with full output — Tauri 2 surfaces missing permissions as **build errors** on the capability schema before runtime.

## Pair with

- [rule 04-stage-boundary](../rules/04-stage-boundary.md) — replacing updater pubkey is Stage D, not now
- [rule 06-verification-required](../rules/06-verification-required.md) — `cargo build` after any capability edit
- `agent-desktop-verify-before-done` — especially the `--boot` flag to confirm tray/shortcut still work
- `agent-desktop-secret-and-auth` — if the plugin handles authentication flows (shell:open for OAuth)
