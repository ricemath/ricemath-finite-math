#!/usr/bin/env bash
# Build the C library, then build and test the Fortran package in target/fortran.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --offline --locked -j 2 --release -p ricemath-finite-math-capi
mkdir -p target/fortran/lib
cp target/release/libricemath_finite_math_capi.a target/fortran/lib/
out="$PWD/target/fortran"
cd fortran
args=(--flag "-std=f2018 -Wall -Werror" --link-flag "-L$out/lib")
fpm test "${args[@]}"
if [ -f README.md ]; then
  fpm run --example example "${args[@]}" > "$out/example.actual"
  awk '/^<!-- example output -->$/ { m = 1; next } m && /^```/ { if (b) exit; b = 1; next } b' README.md > "$out/example.expected"
  test -s "$out/example.expected"
  diff -u "$out/example.expected" "$out/example.actual"
  # The program printed in README.md is compiled on its own, run, and compared with its output block.
  rm -rf "$out/readme" && mkdir -p "$out/readme"
  awk '/^## Example$/ { s = 1; next } s && /^```fortran$/ { p = 1; next } p && /^```$/ { exit } p' README.md > "$out/readme/program.f90"
  test -s "$out/readme/program.f90"
  gfortran -std=f2018 -Wall -Werror -J "$out/readme" src/ricemath_finite_math.f90 "$out/readme/program.f90" \
    -o "$out/readme/program" -L"$out/lib" -lricemath_finite_math_capi -lpthread -ldl -lm
  "$out/readme/program" > "$out/readme/program.actual"
  awk '/^<!-- example output -->$/ { m = 1; next } m && /^```/ { if (b) exit; b = 1; next } b' README.md > "$out/readme/program.expected"
  test -s "$out/readme/program.expected"
  diff -u "$out/readme/program.expected" "$out/readme/program.actual"
fi
