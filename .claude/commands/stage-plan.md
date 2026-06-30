---
description: Plan a Stage C/D slice for agent-desktop — reads the design spec, locates the right stage, lists affected files, writes a stage plan file mirroring Stage B's structure.
---

# /stage-plan — agent-desktop stage planning

Pick the right stage, surface the files a feature would touch, and emit a stage plan file under `docs/superpowers/plans/`. Mirrors the existing `stage-b.md` template so the SDD tooling (`superpowers:subagent-driven-development`) parses it.

## When to invoke

- `用户: /stage-plan C` — plan Stage C
- `用户: /stage-plan D` — plan Stage D
- `用户: /stage-plan` — ask which stage
- `用户: 帮我规划 Stage C`

## What this does

1. **Read the spec**: `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` to confirm the stage's scope.
2. **Read the existing stage plans**: `docs/superpowers/plans/2026-06-30-agent-desktop-stage-{a,b}.md` to mirror format.
3. **Read stage progress**: `CLAUDE.md` §9 to confirm the target stage is the active one.
4. **List affected files** by reading the spec sections + current stub locations (e.g. `Err(AppError::Internal("X: Stage C"))`).
5. **Emit a stage plan file** at `docs/superpowers/plans/2026-06-30-agent-desktop-stage-{c,d}.md`.
6. **Suggest next actions**: run `superpowers:brainstorming` for any item still ambiguous, then `superpowers:subagent-driven-development` to execute.

## Plan file format (mirror Stage B)

```markdown
# Stage C — 业务接入与流式 UI

**日期**: YYYY-MM-DD
**目标**: Wire to Java backend, ship agent CRUD + chat streaming UI + settings sync
**Base commit**: <frozen hash from `git rev-parse HEAD` at plan time>
**Spec reference**: §6 SSE, §7 auth, §8 features, §10 IPC
**Status**: ⏳ planning / 🔄 in progress / ✅ done

## Global constraints
(inherited from earlier stages — Tauri 2, CSP, keyring-only, Biome)

## Tasks

### Task 1 — Login + logout + me
- [ ] ...
- [ ] ...

### Task 2 — Agent CRUD
...
```

## Output example

```
$ /stage-plan C
Reading spec...   ✓ 7 relevant sections
Reading stage-b...  ✓ format mirror
Listing stubs in commands/*.rs...  ✓ 11 Stage C stubs
Generating plan...  ✓ written to docs/superpowers/plans/2026-06-30-agent-desktop-stage-c.md

Stage C plan: docs/superpowers/plans/2026-06-30-agent-desktop-stage-c.md
Tasks: 12 (auth=3, agents=5, chat=2, settings=2)
Next: superpowers:brainstorming → superpowers:subagent-driven-development
```

## Implementation notes

- Use the `stage-planner` subagent (when available) for the heavy lifting
- Don't try to invent Stage C tasks without spec backing — Stage C must trace to spec §6-§8
- If the spec doesn't mention a feature, surface that and ask before planning
- Tasks must use `- [ ]` checkbox syntax for SDD tooling

## Pair with

- [rule 04-stage-boundary](../rules/04-stage-boundary.md) — the rule
- `agent-desktop-stage-planning` skill — the long-form version
- `stage-planner` subagent — the worker
- `superpowers:brainstorming` → `superpowers:writing-plans` — the meta pipeline