#!/usr/bin/env bash
# Copy LICENSE-MIT, LICENSE-APACHE and NOTICE from the repository root into python/, so that
# `maturin build` in python/ puts them in the wheel's *.dist-info/licenses/ folder. Run it before every
# `maturin build` that makes a wheel. The copy is made from the root, so the root copy is the one that counts.
# Usage: bash tools/python/stage_licences.sh   (any working folder; the repository is found from this file)
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)

for f in "${licences[@]}"; do
  if [ ! -f "$repo/$f" ]; then
    echo "stage_licences: missing $f in the repository root; no wheel is built without it" >&2
    exit 1
  fi
done

for f in "${licences[@]}"; do
  cp "$repo/$f" "$repo/python/$f"
done
echo "stage_licences: copied ${licences[*]} into python/"
