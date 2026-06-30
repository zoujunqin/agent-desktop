---
description: Show the IPC stack status — which Rust commands exist, which frontend exports wrap them, any stubs left for Stage C, the SSE channel flow.
---

# /ipc-status — agent-desktop IPC inventory

Generate a static report of the current state of the Tauri command layer without needing the app to boot. Useful before/during Stage C to see what's stubbed.

## What this reports

1. **Rust commands** (from `src-tauri/src/commands/*.rs` `#[tauri::command]` annotations)
2. **Registration** (presence in `tauri::generate_handler![...]` in `commands/mod.rs`)
3. **Stubs vs wired** (commands returning `AppError::Internal/Auth("X: Stage C")` are stubbed)
4. **Frontend exports** in `src/lib/api-client.ts` mapping each name 1:1
5. **Routes consuming** (grep `src/routes/` for `api-client` calls)

## Steps

1. Find all `#[tauri::command]` functions across `src-tauri/src/commands/`.
2. Find all names in `tauri::generate_handler!`.
3. Diff — name in Rust but not registered = bug; registered but not defined = bug.
4. For each registered command, search for `AppError::Internal(... "Stage C")` / `AppError::Auth(... "Stage C")` to flag stub status.
5. List `export const xxx = ...` from `src/lib/api-client.ts`.
6. Grep `src/routes/`, `src/components/`, `src/features/` (if exists) for usages of these exports.

## Output

A markdown table:

| Rust cmd | Registered | Status | Frontend export | Consumed in |
|----------|------------|--------|-----------------|-------------|
| login    | ✅          | stub (Stage C) | `login`        | — |
| list_agents | ✅      | stub (Stage C) | `listAgents`  | — |
| app_version | ✅       | wired         | `appVersion`   | routes/health.tsx |
| ...      |            |              |                 | |

Plus a summary: "13 of 14 commands are Stage C stubs; only `logout`, `app_version`, `get_active_env`, `switch_environment`, `chat_stream` (functional but no backend) are wired."

## Why this exists

Stage C's job is to flip stubbed commands into real implementations. This command gives a single-screen view of where you are, so a planner can target the right files without re-reading every `commands/*.rs`.

## Pair with

- `agent-desktop-add-ipc-command` — to know the recipe for replacing a stub.
- `agent-desktop-stage-planning` — to slot the work into Stage C.
- `agent-desktop-verify-before-done` — to confirm a flipped stub still passes verification.
