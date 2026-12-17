#!/usr/bin/env bash
# Build the C library, then install and test the package in target/r.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --offline --locked -j 2 --release -p ricemath-finite-math-capi
mkdir -p target/r/lib target/r/build
export RICEMATH_INCLUDE="$PWD/capi/include"
export RICEMATH_LIB="$PWD/target/release/libricemath_finite_math_capi.a"
export RICEMATH_HEADER="$RICEMATH_INCLUDE/ricemath_finite_math.h"
(cd target/r/build && R CMD build ../../../r)
R CMD INSTALL --no-lock --library=target/r/lib target/r/build/ricemathfinitemath_*.tar.gz
cargo run --offline --locked -j 2 --quiet -p ricemath-finite-math-wasm --example fixture_results > target/r/fixture_results.tsv
export R_LIBS="$PWD/target/r/lib${R_LIBS:+:$R_LIBS}"
export RICEMATH_FINITE_MATH_RESULTS="$PWD/target/r/fixture_results.tsv"
(cd r/tests && Rscript testthat.R)
if [ -f r/README.md ]; then
  Rscript r/examples/example.R > target/r/example.actual
  awk '/^<!-- example output -->$/ { m = 1; next } m && /^```/ { if (b) exit; b = 1; next } b' r/README.md > target/r/example.expected
  test -s target/r/example.expected
  diff -u target/r/example.expected target/r/example.actual
fi
