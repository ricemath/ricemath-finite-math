#!/usr/bin/env bash
# Build the C library, then build and test the Fortran package in target/fortran.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --offline --locked -j 2 --release -p ricemath-finite-math-capi
mkdir -p target/fortran/lib
cp target/release/libricemath_finite_math_capi.a target/fortran/lib/
out="$PWD/target/fortran"
cd fortran
args=(--build-dir "$out/build" --flag "-std=f2018 -Wall -Werror" --link-flag "-L$out/lib")
fpm test "${args[@]}"
if [ -f README.md ]; then
  fpm run --example example "${args[@]}" > "$out/example.actual"
  awk '/^<!-- example output -->$/ { m = 1; next } m && /^```/ { if (b) exit; b = 1; next } b' README.md > "$out/example.expected"
  test -s "$out/example.expected"
  diff -u "$out/example.expected" "$out/example.actual"
fi
