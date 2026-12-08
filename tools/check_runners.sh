#!/usr/bin/env bash
# Fails when a workflow file under the given directory names a retired macOS runner
# (macos-13 or macos-14). Usage: tools/check_runners.sh [DIR]
set -euo pipefail
dir="${1:-.github/workflows}"
[ -d "$dir" ] || exit 0
hits=$(grep -rEn 'macos-1[34]([^0-9]|$)' --include='*.yml' "$dir" || true)
if [ -n "$hits" ]; then
  printf 'retired macOS runner named (use macos-15-intel or macos-15):\n%s\n' "$hits" >&2
  exit 1
fi
