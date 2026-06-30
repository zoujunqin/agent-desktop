---
name: security-audit
description: Periodic security sweep for agent-desktop — fans out security-auditor across src/, src-tauri/, .claude/, tauri.conf.json, capabilities/. Produces P0/P1/P2 report at docs/superpowers/audits/YYYY-MM-DD-security.md. Use before Stage C/D release and quarterly.
---

# Workflow: security-audit

Comprehensive security sweep of the agent-desktop codebase. Uses `security-auditor` (opus, read-only) for depth, then synthesizes a prioritized report. Use before Stage C/D release cut, and quarterly as a recurring review.

## When to invoke

- `用户: /security-audit`
- Before Stage C/D release
- After any auth/keyring/CSP/capability change (post-`security-auditor` review as a delta check)
- Quarterly as a recurring audit
- After a security-related GitHub issue is filed

## Phases

### Phase 1 — Scope

Define what to audit:

- **Default scope**: entire codebase (`src/**`, `src-tauri/**`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/`, `.claude/hooks/` itself)
- **Delta scope** (optional, for re-audits): `git diff <last-audit-commit>..HEAD` paths
- **Narrow scope** (default if a specific concern raised): e.g. just `secrets.rs` + `http_client.rs` + `commands/auth.rs`

### Phase 2 — Adversarial Sweep

Dispatch `security-auditor` with the scoped path list. The agent:

- Greps for token / password / secret leakage in `src/**`
- Audits CSP in `tauri.conf.json`
- Audits capability permissions in `capabilities/default.json` against spec §10.1 blacklist
- Verifies `redact()` is called for every sensitive log field
- Checks for URL token leaks across `src/**` and `src-tauri/**`
- Confirms Stage boundary (no business logic in `commands/*.rs`)

The agent runs in read-only mode; multiple parallel dispatches OK for independent surface (e.g. one worker per directory).

### Phase 3 — Adversarial Verify (optional but recommended)

If `security-auditor` flagged any P0/P1, dispatch an independent verifier per finding:

> "The following P0 finding was reported:
>  - <file>: <claim>
>  Verify: is this real? Default to REFUTED if uncertain. Provide a counter-argument or reproduction."

Drop any finding that can't be reproduced or where the verifier side-effects the codebase to demonstrate (the verifier is read-only).

### Phase 4 — Report

Synthesize into:

```markdown
## Security Audit — YYYY-MM-DD

**Scope**: <comma-separated paths>
**Reviewers**: security-auditor (opus, ×N), independent verifiers (×M)

### P0 — block release
[verified findings only]

### P1 — fix in next iteration
[verified findings only]

### P2 — backlog
[advisor-flagged, may not be fully reproduced]

### Coverage
- credential leakage scan: ✓
- CSP audit: ✓
- capability blacklisted items: ✓
- redaction completeness: ✓
- URL token scan: ✓
- stage boundary: ✓

### Files audited
<count>

### Recommendation
BLOCK / APPROVE / APPROVE WITH NITS
```

Write to `docs/superpowers/audits/YYYY-MM-DD-security.md`. Update `CLAUDE.md` §9 with a one-line link.

## Implementation notes

- Always run `security-auditor` — this is the workflow's primary worker.
- The verifier loop is what makes the report trustworthy: don't skip it for P0 findings.
- Don't fabricate coverage: if you couldn't grep a path, say so.
- For `docs/superpowers/audits/`, create the directory if it doesn't exist.

## Pair with

- [rule 02-tokens-rust-only](../rules/02-tokens-rust-only.md)
- [rule 05-secret-redaction](../rules/05-secret-redaction.md)
- [rule 04-stage-boundary](../rules/04-stage-boundary.md)
- `security-auditor` subagent — the worker
- `agent-desktop-secret-and-auth` skill — depth on the auth surface
- `agent-desktop-tauri-plugin` skill — depth on capability audit
- `review-changes` workflow — sibling, scoped to PR diffs