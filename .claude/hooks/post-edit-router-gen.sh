#!/usr/bin/env bash
# PostToolUse hook: after editing files under src/routes/
# Auto-runs `pnpm router:gen` to keep routeTree.gen.ts in sync.
# Failures are reported but do not block future edits (Claude can choose to retry).

set -euo pipefail

INPUT="$(cat)"

FILE_PATH="$(echo "$INPUT" | grep -o '"file_path"[^"]*"[^"]*"' | head -1 | sed 's/.*: *"//;s/"$//')"

case "$FILE_PATH" in
  */src/routes/*) ;;
  *) exit 0 ;;
esac
# Skip the generated file itself
case "$FILE_PATH" in
  */src/routeTree.gen.ts) exit 0 ;;
esac

PROJECT_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$PROJECT_ROOT"

echo "[post-edit-router-gen] regenerating after editing ${FILE_PATH}..." >&2

if ! command -v pnpm >/dev/null 2>&1; then
  echo "[post-edit-router-gen] pnpm not on PATH; skipping. Run manually: pnpm router:gen" >&2
  exit 0
fi

if ! pnpm router:gen 2>&1 | tee /tmp/router-gen.log; then
  cat >&2 <<'EOF'
[post-edit-router-gen] FAIL — pnpm router:gen did not succeed.

Investigate /tmp/router-gen.log or run it manually:
  pnpm router:gen

Common causes:
  - Route file name doesn't match TanStack Router conventions (kebab-case.tsx or folder/index.tsx)
  - __root.tsx missing or misconfigured
  - Generated file was edited manually (use scripts regenerate it)
EOF
  exit 2
fi

exit 0
