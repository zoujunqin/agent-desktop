---
name: agent-desktop-stage-planning
description: Use when planning a Stage C/D slice of agent-desktop work, when reading the design spec, or when deciding what files a feature would touch — enforces the existing staged plan structure under docs/superpowers/ and keeps feature work aligned with Stage B → C → D boundaries.
---

# Stage planning in Agent Desktop

The project ships in four explicit stages with plans checked into the repo. New work should always land in the right stage and slot into the right plan file — ad-hoc features that don't fit a stage create drift, and "Stage B+½" work tends to harden into accidental tech debt.

## When to use

- Picking up a new feature request and not sure where it lives.
- Reading `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` and trying to plan from it.
- Reviewing whether a proposed change is "in scope" right now.
- Estimating file/area touch for a feature.

## Stage map (authoritative)

| Stage | Goal | Status | Plan file |
|---|---|---|---|
| **A** | Minimal runnable Tauri 2 + React 19 shell (Vite + routing + i18n + theme) | ✅ done | `docs/superpowers/plans/2026-06-30-agent-desktop-stage-a.md` |
| **B** | Native capability + Rust services + IPC bridge (9 plugins, keyring, HttpClient, SSE relay, 14 commands, /health page) | ✅ done | `docs/superpowers/plans/2026-06-30-agent-desktop-stage-b.md` |
| **C** | Wire to Java backend: login/logout/me, agent CRUD, chat streaming UI, settings sync | ⏳ next | (to be created when starting Stage C; mirror Stage B's structure) |
| **D** | Replace updater pubkey placeholder, Vitest unit + Playwright E2E, GitHub Actions CI (quality + build matrix), `cargo-deny` | ⏳ future | (to be created) |

## Spec → Stage → File mapping

When a feature question lands, walk this table to land it in the right place:

| Feature area | Spec section | Likely stage | File root |
|---|---|---|---|
| Login UI, register, logout, session restore | §7.2, §8 | C | `src/features/auth/`, `src/routes/login.tsx`, `src-tauri/src/commands/auth.rs` |
| Agent CRUD UI + forms + validation | §8 | C | `src/features/agents/`, `src/routes/agents/`, `src-tauri/src/commands/agents.rs` |
| Chat streaming, messages, history | §6, §8 | C | `src/features/chat/`, `src/routes/chat/`, `src-tauri/src/commands/chat.rs`, `src-tauri/src/services/sse_relay.rs` |
| Settings UI (account, appearance, env) | §7.4, §8 | C | `src/features/settings/`, `src/routes/settings/`, `src-tauri/src/commands/settings.rs` |
| Theme tokens expansion, multi-theme | §11 | C or D | `src/styles/themes/` |
| Theme-aware markdown rendering | §11 | C | `src/components/` |
| Updater signature + auto-update UX | §12 | D | `src-tauri/tauri.conf.json` `plugins.updater.pubkey`, `src/features/settings/updates.tsx` |
| Vitest unit tests | §15 | D | new `tests/` alongside `src/` |
| Playwright E2E | §15 | D | new `e2e/` |
| GitHub Actions | §15 | D | new `.github/workflows/` |
| Cargo-deny + dependency audit | §3.4 | D | new `deny.toml` |

If the feature doesn't fit any of these cells, ask the user where it should land before starting.

## How a Stage plan is structured

Look at `docs/superpowers/plans/2026-06-30-agent-desktop-stage-b.md` for the canonical template. Each plan follows:

1. **Goal + Architecture note** — what this stage adds; "pure infra" / "business" / "release readiness" labels.
2. **Spec reference** — point to the relevant § of `specs/2026-06-30-agent-desktop-design.md`.
3. **Base commit** — frozen commit hash the plan starts from. This is what `BASE` in `superpowers/sdd/review-package` reads.
4. **Global Constraints** — pre-existing rules from earlier stages that still apply (Tauri 2, CSP, keyring-only, etc.).
5. **Tasks** — checkbox (`- [ ]`) list. Each has:
   - **Files**: (create/modify)
   - **Steps**: numbered, exact code/CLI snippets
   - Often a **step "Verify"** or "TDD" sub-section

When you write Stage C/D plans, mirror this exactly. The sdd tooling (`superpowers:subagent-driven-development`) parses checkbox syntax — non-standard task formats break it.

## What "in scope" means for each stage

- **Stage C is the only stage that touches business features**. Don't sprinkle business logic into Stage B or backport it. Stage B's stubs (`Err(AppError::Internal("X: Stage C"))`) are intentional borders — replacing them is Stage C's job, not Stage B's.
- **Stage D is the only stage that hardens releases**. Real updater public keys, tests, CI, dependency gating. Don't start those mid-stage; they deserve their own plan + reviews.
- **Spec conformance beats feature richness**. If the spec doesn't mention something, a feature request for it should be raised back to the user / design owner before being planned.

## Cross-stage invariants (don't break)

These are rules that hold across every stage and must not be regressed:

1. **HTTP-only-via-Rust**: frontend never `fetch()`es the backend directly.
2. **Tokens-only-in-Rust**: keyring is the only token store.
3. **CSP strict default**: anything new must fit inside the existing CSP, or update it explicitly with rationale in the PR.
4. **Tauri 2 capability minimal**: no `shell:allow-execute`, no `fs:default`, etc.
5. **Biome only**: no ESLint, no Prettier; the `biome.json` ignore list includes `dist/`, `src-tauri/target/`, `src/components/ui/`, `src/routeTree.gen.ts`.
6. **Path alias `@/*`**: every cross-folder import goes through `@/`. Don't introduce relative `../../../` chains.
7. **Tauri command snake_case / JS export camelCase**: lock the convention; see `agent-desktop-add-ipc-command` skill.

## Adding a feature that's not in any plan

1. Open `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` and search for the feature. If absent → ask the user to confirm it's an intended addition before planning.
2. Locate the stage (C or D) per the table above. If neither fits cleanly → propose a new stage with explicit goal before creating tasks.
3. Create a new plan file under `docs/superpowers/plans/2026-06-30-agent-desktop-stage-{x}.md` using the Stage B template.
4. Use `superpowers:brainstorming` to refine intent → `superpowers:writing-plans` to draft → `superpowers:subagent-driven-development` to execute.
5. Add tasks to `.superpowers/sdd/task-{N}-brief.md` / `-report.md` as execution proceeds.

## When NOT to use this skill

- Trivial single-file edits where the staging is obviously clear (use `agent-desktop-add-ipc-command` or `agent-desktop-verify-before-done` instead).
- Reading the spec for context (just read it; this skill is for planning).

## Related files

- `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` — the spec, full design.
- `docs/superpowers/plans/2026-06-30-agent-desktop-stage-a.md` — first stage plan
- `docs/superpowers/plans/2026-06-30-agent-desktop-stage-b.md` — current/just-completed stage plan (template to mirror)
- `.superpowers/sdd/` — task briefs, reports, review diffs — check for any in-flight work before starting a new task.
- `CLAUDE.md` §9 — progress snapshot at a glance.

## Pair with

- [rule 04-stage-boundary](../rules/04-stage-boundary.md) — the rule this skill enforces
- `stage-planner` subagent (`.claude/agents/stage-planner.md`) — for splitting a spec into a checklist
- `/stage-plan` command (`.claude/commands/stage-plan.md`) — one-keystroke invocation
- `superpowers:brainstorming` → `superpowers:writing-plans` → `superpowers:subagent-driven-development` — the meta pipeline this skill slots into
