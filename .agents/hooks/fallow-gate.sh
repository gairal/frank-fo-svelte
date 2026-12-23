#!/usr/bin/env bash
set -euo pipefail

INPUT="$(cat)"

PARSED="$(printf '%s' "$INPUT" | bun -e '
  const data = JSON.parse(await Bun.stdin.text());
  const cmd = data?.toolCall?.args?.CommandLine ?? "";
  const cwd = data?.cwd ?? process.cwd();
  console.log(JSON.stringify({ cmd, cwd }));
' 2>/dev/null || true)"

if [ -z "$PARSED" ]; then
  printf '{"decision":"allow"}\n'
  exit 0
fi

CMD="$(printf '%s' "$PARSED" | bun -e 'console.log(JSON.parse(await Bun.stdin.text()).cmd)')"
CWD="$(printf '%s' "$PARSED" | bun -e 'console.log(JSON.parse(await Bun.stdin.text()).cwd)')"

# Only gate git commit and git push commands (skip when --no-verify is passed).
if ! printf '%s' "$CMD" | grep -Eq '(^|[;&|[:space:]])git[[:space:]]+(commit|push)([[:space:]]|$)'; then
  printf '{"decision":"allow"}\n'
  exit 0
fi

if printf '%s' "$CMD" | grep -Eq '(^|[[:space:]])--no-verify([[:space:]]|$)'; then
  printf '{"decision":"allow"}\n'
  exit 0
fi

cd "$CWD" 2>/dev/null || {
  printf '{"decision":"allow"}\n'
  exit 0
}

command -v bunx >/dev/null 2>&1 || {
  printf '{"decision":"allow"}\n'
  exit 0
}

UPSTREAM="$(git rev-parse --abbrev-ref --symbolic-full-name '@{upstream}' 2>/dev/null || true)"
if [ -n "$UPSTREAM" ]; then
  BASE="$(git merge-base "$UPSTREAM" HEAD 2>/dev/null || echo "$UPSTREAM")"
else
  BASE="main"
fi

set +e
bunx fallow audit --base "$BASE" --quiet --gate-marker agent >&2
STATUS=$?
set -e

if [ "$STATUS" -eq 1 ]; then
  printf '{"decision":"deny","reason":"fallow audit blocked commit/push due to new issues — run bunx fallow audit --format json --quiet to inspect and fix them."}\n'
  exit 0
fi

# Exit 0 (clean) or any non-gate error (fail open).
printf '{"decision":"allow"}\n'
