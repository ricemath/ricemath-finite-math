#!/usr/bin/env bash
# Gate of the PHP package: tests of php/ over the C library built from this repository.
set -euo pipefail
here=${BASH_SOURCE[0]}
[[ $here == */* ]] || here=./$here
cd "${here%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

fail() { echo "PHP gate: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2 ($(php -r 'echo PHP_VERSION;'))"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"

echo "PHP: the generated files are up to date"
python3 tools/gen_php.py --check || fail "run tools/gen_php.py and commit the result"

echo "PHP: build the C library"
cargo build --release --offline --locked -p ricemath-finite-math-capi
LIB="$PWD/target/release/libricemath_finite_math_capi.so"
[ -f "$LIB" ] || fail "the C library $LIB was not built"
mkdir -p target/php

# The replay data is the data of the Java replay test: tests/fixtures/finite.tsv and
# finite_f32.tsv. No command of the Java step writes it, so the test reads it from the tree.

echo "PHP: php -l on each file"
find php -name '*.php' -not -path 'php/vendor/*' | sort | while read -r f; do
  php -l "$f" >/dev/null || fail "syntax error in $f"
done

export RICEMATH_FINITE_MATH_LIB="$LIB"
for t in php/tests/*.php; do
  echo "PHP test $t"
  php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "$t"
done
echo "PHP gate: ok"
