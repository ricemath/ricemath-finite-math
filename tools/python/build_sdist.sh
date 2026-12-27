#!/usr/bin/env bash
# Build the Python source package. maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the
# repository root; a copy in python/ makes it stop ("File ... was already added"). So the three files
# are moved out of python/ for the build and put back by a trap at EXIT, also after a failure.
# Usage: tools/python/build_sdist.sh OUT_FOLDER   (MATURIN=... selects another maturin command)
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 OUT_FOLDER" >&2
  exit 2
fi
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out_arg="$1"
mkdir -p "$out_arg"
out="$(cd "$out_arg" && pwd)"
stash="$(mktemp -d "${TMPDIR:-/tmp}/sdist-licences.XXXXXX")"
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)

restore() {
  for f in "${licences[@]}"; do
    if [ -e "$stash/$f" ]; then
      mv -f "$stash/$f" "$repo/python/$f"
    fi
  done
  rm -rf "$stash"
}
trap restore EXIT

for f in "${licences[@]}"; do
  if [ -e "$repo/python/$f" ]; then
    mv "$repo/python/$f" "$stash/$f"
  fi
done

cd "$repo/python"
${MATURIN:-maturin} sdist --out "$out"
