#!/usr/bin/env bash
# Install the Python source package into a new virtual environment with no built C library,
# then run the replay test on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <folder with the .tar.gz> <results file>" >&2
  exit 2
fi
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
test -s "$results" || { echo "results file missing or empty: $results" >&2; exit 1; }
archives=("$sdist_dir"/*.tar.gz)
if [ "${#archives[@]}" -ne 1 ] || [ ! -f "${archives[0]}" ]; then
  echo "expected exactly one .tar.gz in $sdist_dir" >&2
  exit 1
fi
archive="${archives[0]}"

work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_FINITE_MATH_LIB PYTHONPATH

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

if python3 -I -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --no-deps --no-build-isolation --quiet "$archive"
else
  # maturin is only a program here: build a wheel from the unpacked archive.
  mkdir "$work/unpacked" "$work/wheels"
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "$archive" "$work/unpacked"
  (cd "$work/unpacked"/*/ && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index --quiet "$work"/wheels/*.whl
fi

site="$("$py" -I -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
if [ -e "$site/pyrmathfinitemath/_lib" ]; then
  echo "FAIL: the install holds a _lib/ folder" >&2
  exit 1
fi

mkdir "$work/run"
cd "$work/run"
# The ctypes layer must load the pyo3 module file itself: no C library is installed.
"$py" -I -c '
import pyrmathfinitemath._native as n
from pathlib import Path
name = Path(n.LIB._name)
module = n.module_file()
assert module is not None and name.resolve() == module.resolve(), (str(name), str(module))
assert "_native_pyo3" in name.name, name
print("ctypes layer loaded the module file:", name.name)
'
PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider --rootdir=. "$repo/python/pyo3/tests/test_replay.py"
echo "sdist install check OK"
