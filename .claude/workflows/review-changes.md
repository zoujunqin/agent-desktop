---
name: review-changes
description: Multi-agent PR/diff review for agent-desktop. Fans out rust-reviewer + ts-reviewer in parallel; adds security-auditor when secrets.rs / capabilities / CSP touched. Synthesizes a single BLOCK / APPROVE report.
---

# Workflow: review-changes

Parallel review across the Rust / TS / security surfaces, then synthesize into one actionable report. Use before merging a non-trivial PR, or as a `/review` shortcut for the current diff.

## When to invoke

- `用户: /review-changes`
- `用户: 帮我审一下当前 diff`
- Before opening a PR with more than 3 file changes
- After a Stage C stub replacement

## Phases

### Phase 1 — Discover

Surface the diff:

- `git diff --name-only HEAD~N..HEAD` (or default: `git diff --name-only HEAD`)
- `git diff HEAD` for full content

Group changed files into:

- **Rust surface** (`src-tauri/**`)
- **TS surface** (`src/**`)
- **Sensitive** (subset of either): anything touching `secrets.rs` / `capabilities/` / `tauri.conf.json` / `commands/auth.rs`

### Phase 2 — Parallel Review

| Worker    | Scope                                            | Output                              |
|-----------|--------------------------------------------------|-------------------------------------|
| rust-reviewer | all changed `src-tauri/**` files             | markdown findings (P0/P1/P2)        |
| ts-reviewer   | all changed `src/**` files                   | markdown findings (P0/P1/P2)        |
| security-auditor | IF sensitive files in diff               | markdown findings                   |

Run the first two in parallel. Layer in `security-auditor` only if secrets / capabilities / CSP files changed.

### Phase 3 — Synthesize

Combine into one report:

```markdown
## Review — <branch or commit>

### Counts
- P0: <n>
- P1: <n>
- P2: <n>

### Top findings (deduped)
1. <most important>
2. ...

### Worker reports
- rust-reviewer: <path or inlined>
- ts-reviewer: <path or inlined>
- security-auditor: <path or inlined> (if invoked)

### Recommendation
BLOCK / APPROVE / APPROVE WITH NITS
```

Write the synthesized report to `docs/superpowers/reviews/YYYY-MM-DD-<branch>.md`.

## Implementation notes

- Use `Agent` tool to dispatch workers in parallel when the platform supports it; otherwise serial.
- If a worker returns findings without file:line citations, drop them.
- If no changes detected, return early with "no diff to review".
- Don't try to fix findings — that's the developer's job.

## Pair with

- [rule 06-verification-required](../rules/06-verification-required.md) — review is part of done-criteria
- `agent-desktop-verify-before-done` — `pnpm typecheck` + `cargo check` should be clean before review has confidence
- `security-audit` workflow — sibling, scoped to security-only
- All 3 reviewers: `rust-reviewer`, `ts-reviewer`, `security-auditor`