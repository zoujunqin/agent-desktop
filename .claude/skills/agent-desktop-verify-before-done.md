---
name: agent-desktop-verify-before-done
description: Use when you're about to claim a change works in agent-desktop — runs the project's actual verification commands (pnpm typecheck, biome, cargo check, optional smoke) and requires passing output before any "done" claim.
---

# Verify before declaring done in Agent Desktop

This project has a layered stack where changes ripple across React, TanStack Router/Query, the Rust IPC, the HTTP client, and 9 Tauri 2 plugins. A claim of "done" without running the actual verification commands is a liability — TypeScript strict + `noUncheckedIndexedAccess` + `exactOptionalPropertyTypes` will reject half-finished work, and `cargo check` will catch Rust signature mismatches before they reach runtime.

## When to use

- Before saying "done" / "fixed" / "ready for review" / "works" — any time you're about to be finished with a task.
- Before opening a PR.
- After a multi-file edit, before the next edit.

## Use when

- Before saying "done" / "fixed" / "ready for review" / "works" — any time you're about to be finished with a task.
- Before opening a PR.
- After a multi-file edit, before the next edit.

## When NOT to use this skill

- For trivial one-line fixes (typo, comment) → just edit and stop
- For pure planning / brainstorming → no need to run commands yet
- For Stage D CI setup → that's automated; this is for local dev

## Hard rule

**No completion claim without executed commands and observed passing output.**

A diff written is not a feature verified. A "should work" statement is not verification.

## Minimum verification bar

Run at least the matching subset. Copy-paste the command, not your guess of it.

### TypeScript / Vite side

```bash
pnpm typecheck
```

Expect: exit 0, zero errors. TypeScript strict + `noUncheckedIndexedAccess` + `exactOptionalPropertyTypes` are all on — non-null assertions won't slip through.

```bash
pnpm lint
```

Expect: Biome reports zero errors. Warnings about `noExplicitAny` and `useImportType` are allowed but should trend down over time.

If you touched routes:

```bash
pnpm router:gen
```

Expect: `routeTree.gen.ts` regenerated. If it didn't change, no new routes were detected — confirm your file naming matches TanStack Router conventions (`my-page.tsx` style; subdirectory `my-page/index.tsx` also works).

### Rust side

```bash
cargo check --manifest-path src-tauri/Cargo.toml
```

Expect: compiles, no warnings you introduced. Note pre-existing warnings from Tauri 2 / reqwest as baseline; don't claim "no warnings" if there were any before your edit.

If you changed signatures or error mapping:

```bash
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

Expect: existing unit tests still pass. Covering tests added in `config.rs`, `error.rs`, `sse_relay.rs` (when wired), `secrets.rs` patterns.

### Cross-layer end-to-end

If your change is user-visible (anything the /health page or future routes exercise), open the app:

```bash
pnpm tauri dev
```

Then in another shell:

```bash
curl -s -o /dev/null -w "HTTP %{http_code}\n" http://localhost:1420/
curl -s http://localhost:1420/src/main.tsx | head -5
```

Then click through the affected UI flow. `/health` should render with `App version` and `Active env` non-"..." after the IPC commands resolve.

### Plugin-capability pairings

If you touched any of the 9 plugins:

```bash
cargo build --manifest-path src-tauri/Cargo.toml
```

Expect: compiles. Tauri 2 emits schema errors for missing or misspelled `permissions` entries **at build time**, before runtime — so a green build means capability wiring is consistent.

## What to put in the "done" claim

A truthful completion message includes:

1. **Commands run**, each with exit status and a sentence summarising output.
2. **Files touched**, as a list or diff summary.
3. **Any known follow-up** that's intentional and not in this change (Stage C, Stage D work, etc.).

Example (good):

> Added `list_agents` command to surface the Stage C stub. Files: `src-tauri/src/commands/agents.rs:18`, `src-tauri/src/commands/mod.rs:51`, `src/lib/api-client.ts:24`. Verified: `pnpm typecheck` (exit 0), `pnpm lint` (0 errors), `cargo check --manifest-path src-tauri/Cargo.toml` (compiles, no new warnings). The command returns `Err(AppError::Internal("list_agents: Stage C"))` until the Java backend exists — this is the agreed Stage B→C boundary.

Example (bad — don't write this):

> Added the command, should work, ready for review.

## Failure modes and what to do

| Symptom | Likely cause | Fix |
|---|---|---|
| `pnpm typecheck` fails with `noUncheckedIndexedAccess` | Array/record access without `?? default` | Handle `undefined` or use `.at()` with a guard |
| `pnpm typecheck` fails with `exactOptionalPropertyTypes` | Passing `undefined` to a field typed `T?` | Either make the field accept `T \| undefined` explicitly, or omit the key |
| `pnpm lint` reports `useImportType` warnings | `import { Foo }` for type-only usage | `import type { Foo }` |
| `cargo check` fails with "missing permission" | New plugin capability not in `capabilities/default.json` | Add the permission string; see `agent-desktop-tauri-plugin` skill |
| `cargo build` warns about unused variant | New `AppError` variant or `StreamEvent` variant never constructed | Construct it at least once, or remove |
| `pnpm router:gen` regenerates an empty file | Your route file path doesn't match conventions | Follow `src/routes/<route>.tsx` (kebab-case) or `src/routes/<route>/index.tsx` |

## Tools that should *never* be claimed done

- "It compiles" without running `pnpm typecheck` AND `cargo check` together.
- "Frontend works" without booting `pnpm tauri dev` and clicking through (Vite preview ≠ Tauri WebView; capability differences exist).
- "Tokens are safe" without the grep guard from `agent-desktop-secret-and-auth` skill returning empty.
- "SSE streaming works" without end-to-end against a real backend — at minimum, confirm the parser with a unit test on synthetic JSON.

## Related

- `superpowers:verification-before-completion` (root skill, applies generally).
- `agent-desktop-add-ipc-command` — covers the specific five-layer touch points that need verification across both sides.
- `agent-desktop-sse-streaming` — covers the cross-layer invariants if streaming is involved.

## Pair with

- [rule 06-verification-required](../rules/06-verification-required.md) — the rule this skill enforces
- [rule 04-stage-boundary](../rules/04-stage-boundary.md) — verify only what's in the current stage
- `/verify` command — the one-keystroke execution
- All other skills — invoke this one **last**, after wiring
