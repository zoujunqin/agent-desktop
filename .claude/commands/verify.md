---
description: Run the agent-desktop verification battery — pnpm typecheck, biome check, cargo check, optional cargo test — and report per-command status.
---

# /verify — agent-desktop verification battery

Run the project's standard verification commands and report a clean status table. Each command must execute; results cannot be summarized from memory.

## What this runs

```bash
pnpm typecheck
pnpm lint
cargo check --manifest-path src-tauri/Cargo.toml
```

If the caller passes `--with-tests`, also run:

```bash
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

If the caller passes `--boot`, finish with:

```bash
pnpm tauri dev   # opened in background; checks the window opens then closes it
```

## Exit semantics

- Run all commands in order even if one fails; report all results.
- Each command's status is one of:
  - ✅ passed (exit 0, expected output)
  - ⚠️ warnings (exit 0, but output contains warnings the user should know about)
  - ❌ failed (exit != 0)
- Tabular output: command | exit | highlights.
- Final verdict: **READY** if all green, **NOT READY** if any red, with a single bullet list of failures.

## Implementation notes

- Use absolute paths; `pnpm` is at the repo root, `cargo` reads the manifest path.
- `pnpm tauri dev` blocks — if `--boot` is requested, run it in the background (`run_in_background: true`), wait 5 seconds for window build, then `TaskStop` and capture logs.
- Don't suppress Biome `noExplicitAny` / `useImportType` warnings; report as ⚠️ only if they predate this session (check `git blame` briefly).
- Tauri build sometimes emits "build complete in X s" — capture and report timing.

## Why this skill exists

The `agent-desktop-verify-before-done` skill already establishes the rule; this command is the one-keystroke execution. Pair them: when finishing a task, run `/verify` then mentally check against the skill's checklist.

## Example output

```
agent-desktop verification
==========================
| Command                                           | Exit | Notes              |
|---------------------------------------------------|------|--------------------|
| pnpm typecheck                                    | 0    | clean              |
| pnpm lint                                         | 0    | 0 errors, 2 warns  |
| cargo check --manifest-path src-tauri/Cargo.toml  | 0    | 2 pre-existing war |
| cargo test --manifest-path src-tauri/Cargo.toml.. | 0    | 4 passed           |

READY — no blockers. Warnings to address later.
```
