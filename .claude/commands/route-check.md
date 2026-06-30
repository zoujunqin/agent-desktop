---
description: Compare src/routes/ with src/routeTree.gen.ts — list missing routes (filesystem has, gen doesn't), orphan routes (gen has, filesystem doesn't), and stale gen file. Suggest the fix command.
---

# /route-check — TanStack Router consistency check

Detect drift between `src/routes/` (source of truth on disk) and `src/routeTree.gen.ts` (generated artifact). Useful after adding/moving/renaming routes, and as a pre-commit sanity check.

## When to invoke

- `用户: /route-check`
- After adding a new `src/routes/foo.tsx` — confirm router regen is needed
- Pre-commit when in doubt about route integrity
- After `pnpm router:gen` — confirm no orphan routes left over

## What this does

1. **List filesystem routes** by `Glob`-ing `src/routes/**/*.tsx` and `src/routes/**/*.ts`
2. **List generated routes** by parsing `src/routeTree.gen.ts` for `Route` identifiers
3. **Diff**:
   - **Missing in gen** — file exists on disk but no `Route` matches → need `pnpm router:gen`
   - **Orphan in gen** — `Route` declared but file removed → likely stale gen
   - **Stale name** — file basename ≠ route name → flag for review

4. **Output** a markdown table with one row per discrepancy + the fix command.

## Steps

```bash
# 1. List filesystem routes
find src/routes -type f \( -name "*.tsx" -o -name "*.ts" \) -not -name "routeTree.gen.ts" \
  | sort

# 2. List gen route identifiers (one per Route declaration)
grep -oE 'Route\s*<[^>]*>\s*\(' src/routeTree.gen.ts \
  | sort -u
```

Then in TypeScript reasoning:
- Map file path → expected route id (e.g. `src/routes/agents/$agentId.tsx` → `agents/$agentId`)
- Map gen `Route<...>` → registered id
- Compute the 3-way diff.

## Output format

```
agent-desktop route integrity
=============================
| Status | Filesystem                         | Generated                              | Action         |
|--------|------------------------------------|----------------------------------------|----------------|
| ✓ ok   | src/routes/__root.tsx              | RootRoute                              | —              |
| ✓ ok   | src/routes/index.tsx               | IndexRoute                             | —              |
| ✓ ok   | src/routes/health.tsx              | HealthRoute                            | —              |
| ⚠ new  | src/routes/settings.tsx            | —                                      | pnpm router:gen|
| ❌ orph | —                                  | OldAgentsRoute                         | pnpm router:gen|

4 routes, 1 missing, 1 orphan. Run: pnpm router:gen
```

Status legend:
- ✓ ok — both sides agree
- ⚠ new — file added, gen not yet regenerated
- ❌ orph — gen has a Route but file removed (stale)
- ❓ mismatch — name drift, manual review needed

## Common pitfalls

1. **File name convention**: TanStack Router wants `my-page.tsx` (kebab) or `my-page/index.tsx` (folder + index). `MyPage.tsx` will work but warn.
2. **Generated file is committed**: never edit `src/routeTree.gen.ts` manually — Biome's ignore list covers it.
3. **Post-edit hook**: `post-edit-router-gen.sh` (Phase 6) auto-runs this after `Edit src/routes/`. If a commit fails due to route drift, that hook isn't firing.

## Implementation notes

- Use `Glob` for filesystem; use `Grep` for gen parsing
- Don't try to understand the generated file's TS — just regex the `Route<...>('...')` pattern
- Skip `__root.tsx` in the orphan check (it's always there even if missing on disk)

## Why this command exists

`pnpm router:gen` is fast, but easy to forget. A 30-second check before commit prevents:
- "I added a route but my page doesn't load" — missing in gen
- "Type errors on import `Route`" — orphan in gen
- "Weird 404 on a route that used to work" — file moved but gen stale

## Pair with

- [rule 03-ipc-architecture](../rules/03-ipc-architecture.md) §「命令名约定」 — routes use the same naming style as commands
- `post-edit-router-gen.sh` — automatic trigger on route edits
- `ts-reviewer` agent — for cross-layer type review when routes change
- `agent-desktop-verify-before-done` — `pnpm router:gen` is part of the verify battery when routes change