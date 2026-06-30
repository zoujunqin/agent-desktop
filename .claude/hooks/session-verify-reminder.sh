#!/usr/bin/env bash
# Stop hook: at session end, check whether /verify was recently run.
# If not, surface a reminder to run it before claiming "done".
#
# Implementation note: we cannot introspect Claude's history from the hook reliably,
# so we approximate by checking a marker file that the /verify command (or runner)
# should write. If the marker is stale or missing, we remind.

set -euo pipefail

MARKER="/tmp/agent-desktop-verify-marker"
NOW="$(date +%s)"
MAX_AGE_SECONDS=$((30 * 60))  # 30 minutes

if [[ -f "$MARKER" ]]; then
  MTIME="$(stat -c %Y "$MARKER" 2>/dev/null || stat -f %m "$MARKER" 2>/dev/null || echo 0)"
  AGE=$((NOW - MTIME))
  if (( AGE < MAX_AGE_SECONDS )); then
    exit 0  # recently verified, no reminder
  fi
fi

cat >&2 <<'EOF'
[session-verify-reminder] Heads up — /verify hasn't been run in the last 30 minutes
(or this session at all).

Per rule 06-verification-required and skill agent-desktop-verify-before-done, completion
claims must be backed by actual command output. Before saying "done", run:

    /verify                # typecheck + lint + cargo check
    /verify --with-tests   # adds cargo test --lib
    /verify --boot         # also launches pnpm tauri dev for smoke

If you're not actually done yet (e.g. mid-task, mid-iteration), ignore this reminder.
EOF

exit 0
