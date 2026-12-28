#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests and the example of the page.
set -euo pipefail
here="${BASH_SOURCE[0]}"
case "$here" in */*) here="${here%/*}" ;; *) here="." ;; esac
cd "$here/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

echo "== Swift: the generated files are up to date =="
python3 tools/gen_swift.py --check

echo "== Swift: the C library =="
cargo build --release --offline --locked -p ricemath-finite-math-capi
LIB_DIR="$PWD/target/release"
[ -f "$LIB_DIR/libricemath_finite_math_capi.so" ] || { echo "Swift: the C library was not built" >&2; exit 1; }

OUT="$PWD/target/swift"
mkdir -p "$OUT"
for f in finite.tsv finite_f32.tsv; do
  [ -f "tests/fixtures/$f" ] || { echo "Swift: the replay file tests/fixtures/$f is missing" >&2; exit 1; }
done
FLAGS=(-Xswiftc -warnings-as-errors -Xlinker "-L$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")

echo "== Swift: build =="
swift build --package-path swift --scratch-path "$OUT" "${FLAGS[@]}"

echo "== Swift: tests =="
swift test --package-path swift --scratch-path "$OUT" "${FLAGS[@]}" 2>&1 | tee "$OUT/test.log"
count=$(grep -oE 'Executed [0-9]+ tests?' "$OUT/test.log" | tail -n 1 | grep -oE '[0-9]+' || true)
[ -n "$count" ] && [ "$count" -gt 0 ] || { echo "Swift: no test was executed" >&2; exit 1; }
if grep -qE "skipped|with [1-9][0-9]* failures" "$OUT/test.log"; then
  echo "Swift: a test was skipped or failed" >&2
  exit 1
fi
echo "Swift: $count tests executed"

echo "== Swift: the example of the page runs =="
python3 -I - swift/README.md "$OUT" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
section = text.split("## A complete example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)\n```", section, re.DOTALL)
output = re.search(r"```text\n(.*?)\n```", section, re.DOTALL)
if not code or not output:
    sys.exit("swift/README.md: the example or its output is missing")
Path(sys.argv[2], "page-example.swift").write_text(code.group(1) + "\n")
Path(sys.argv[2], "expected.txt").write_text(output.group(1) + "\n")
PY
diff -u "$OUT/page-example.swift" swift/Sources/RiceMathFiniteMathExample/main.swift \
  || { echo "Swift: the example on the page is not the program of the package" >&2; exit 1; }
BIN="$(swift build --package-path swift --scratch-path "$OUT" "${FLAGS[@]}" --show-bin-path)"
"$BIN/RiceMathFiniteMathExample" > "$OUT/actual.txt"
diff -u "$OUT/expected.txt" "$OUT/actual.txt" \
  || { echo "Swift: the example output differs from the page" >&2; exit 1; }
echo "Swift: ok"
