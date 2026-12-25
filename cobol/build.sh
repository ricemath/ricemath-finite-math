#!/usr/bin/env bash
# Build the C library, then build and run the COBOL tests and the example (GnuCOBOL 3 or later).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --offline --locked -j 2 --release -p ricemath-finite-math-capi
out="$PWD/target/cobol"
mkdir -p "$out"
lib="$PWD/target/release/libricemath_finite_math_capi.a"
build() {
  nice -n 10 cobc -x -free -fstatic-call -I cobol/copy -I cobol/test -o "$out/$1" "$2" "$lib" -lpthread -ldl -lm
}
build replay cobol/test/replay.cob
build errors cobol/test/errors.cob
build uncertain cobol/test/uncertain.cob
build lp cobol/test/lp.cob
build uexample cobol/example/uncertain.cob
build example cobol/example/example.cob
"$out/replay"
"$out/errors"
"$out/uncertain"
"$out/lp"
"$out/example" > "$out/example.actual"
awk '/^<!-- example output -->$/ { m = 1; next } m && /^```/ { if (b) exit; b = 1; next } b' cobol/README.md > "$out/example.expected"
test -s "$out/example.expected"
diff -u "$out/example.expected" "$out/example.actual"
"$out/uexample" > "$out/uexample.actual"
awk '/^<!-- uncertain example output -->$/ { m = 1; next } m && /^```/ { if (b) exit; b = 1; next } b' cobol/README.md > "$out/uexample.expected"
test -s "$out/uexample.expected"
diff -u "$out/uexample.expected" "$out/uexample.actual"
