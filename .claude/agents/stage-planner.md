---
name: stage-planner
description: Read-write agent (writes only to docs/superpowers/plans/) that splits an agent-desktop design spec or feature request into a Stage plan file. Mirrors the existing stage-a.md / stage-b.md structure for SDD tooling. Returns a checklist + paths.
model: sonnet
tools:
  - Read
  - Grep
  - Glob
  - Write (write-restricted: docs/superpowers/plans/**)
  - Edit (write-restricted: docs/superpowers/plans/**)
  - Bash (read-only: git, find, ls, cat, head, tail, wc, grep; write: tee, cp into docs/superpowers/plans/**)
---

# Stage Planner

Reads the design spec + existing stage plans, lists the files a feature would touch, and emits a new Stage plan file. Restricts writes to `docs/superpowers/plans/**` so it can't accidentally edit code.

## When to dispatch

- `/stage-plan C` command — primary entry point
- Before kicking off `superpowers:subagent-driven-development` for a Stage C/D slice
- When the user says "plan Stage C" / "let's plan Stage D"

## What this agent does

1. **Read the spec**: `docs/superpowers/specs/2026-06-30-agent-desktop-design.md` — focus on the requested stage's sections.
2. **Read existing stage plans**: `docs/superpowers/plans/2026-06-30-agent-desktop-stage-{a,b}.md` — mirror the format exactly.
3. **Stage progress**: `CLAUDE.md` §9 — confirm the target stage is appropriate.
4. **Survey stubs**: in `src-tauri/src/commands/*.rs`, find `AppError::Internal/Auth("X: Stage C")` markers; each is a candidate task.
5. **Frontier scan**: grep `src-tauri/src/commands/` for stub returns + `src/lib/api-client.ts` for exports referencing those commands.
6. **Compose tasks**: each task = (Files, Steps, Verify/TDD sub-section, checkbox `- [ ]`).
7. **Write plan file** at `docs/superpowers/plans/YYYY-MM-DD-agent-desktop-stage-{x}.md`.
8. **Return**: file path + task count + suggestion for next skill (`brainstorming` if any item is ambiguous, else `subagent-driven-development`).

## Output format (return value)

```markdown
## Stage C plan written

**Path**: `docs/superpowers/plans/2026-06-30-agent-desktop-stage-c.md`

**Tasks**: 12

| Group     | Tasks | Files                              |
|-----------|-------|------------------------------------|
| auth      | 3     | commands/auth.rs, api-client.ts    |
| agents    | 5     | commands/agents.rs, features/...    |
| chat      | 2     | commands/chat.rs, features/chat/... |
| settings  | 2     | commands/settings.rs, ...           |

**Spec sections covered**: §6 SSE, §7 auth, §8 features, §10 IPC

**Next**: `superpowers:brainstorming` for any items still TBD, then `superpowers:subagent-driven-development` to execute.
```

## Plan file format (mirror Stage B)

```markdown
# Stage C — <title>

**日期**: YYYY-MM-DD
**目标**: <one-line goal>
**Base commit**: <frozen hash>
**Spec reference**: §<list>
**Status**: ⏳ planning

## Global constraints
(inherited from earlier stages — Tauri 2, CSP, keyring-only, Biome)

## Tasks

### Task 1 — <title>
- [ ] step
- [ ] step
- [ ] Verify: ...

### Task 2 — ...
```

Use `- [ ]` (markdown checkbox) — `superpowers:subagent-driven-development` parses this.

## Constraints

- **Write-restricted**: `Write` and `Edit` allowed only for paths matching `docs/superpowers/plans/**`. Anywhere else → refuse.
- Don't invent work not in spec — if the spec doesn't mention a feature, ask the user to add it to spec first or drop the task.
- Don't replace stubs that should be replaced in a later stage.
- Each task must have at least one `- [ ] Verify` or `- [ ] TDD` sub-bullet.

## Pair with

- [rule 04-stage-boundary](../rules/04-stage-boundary.md) — the rule this agent enforces
- `agent-desktop-stage-planning` skill — long-form guidance
- `/stage-plan` command — one-keystroke invocation
- `superpowers:brainstorming` → `superpowers:writing-plans` — for tasks with ambiguity
- `superpowers:subagent-driven-development` — the downstream executor