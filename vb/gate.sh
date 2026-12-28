#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the example of the page.
# Visual Basic calls the C# assembly, so there is no second wrapper to check.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

echo "== Visual Basic: the C library =="
cargo build --release --offline --locked -p ricemath-finite-math-capi
LIB="$PWD/target/release/libricemath_finite_math_capi.so"
[ -f "$LIB" ] || { echo "Visual Basic: the C library $LIB was not built" >&2; exit 1; }

OUT=target/vb
NOSRC="$PWD/$OUT/nosrc"
rm -rf "$NOSRC"
mkdir -p "$NOSRC"

echo "== Visual Basic: build, no package source, warnings are errors =="
for project in vb/example/Example.vbproj vb/tests/RiceMath.FiniteMath.Vb.Tests.vbproj; do
  dotnet build "$project" -c Release -warnaserror -p:RestoreSources="$NOSRC"
done

echo "== Visual Basic: tests =="
RICEMATH_FINITE_MATH_LIB="$LIB" dotnet "$OUT/bin/RiceMath.FiniteMath.Vb.Tests/Release/net10.0/RiceMath.FiniteMath.Vb.Tests.dll"

echo "== Visual Basic: the example of the page runs =="
mkdir -p "$OUT/page"
python3 -I - vb/README.md "$OUT/page/expected.txt" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
section = text.split("## A complete example", 1)[1].split("\n## ", 1)[0]
output = re.search(r"```text\n(.*?)\n```", section, re.DOTALL)
if not re.search(r"```vb\n.*?\n```", section, re.DOTALL) or not output:
    sys.exit("vb/README.md: the example or its output is missing")
Path(sys.argv[2]).write_text(output.group(1) + "\n")
PY
RICEMATH_FINITE_MATH_LIB="$LIB" dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/page/actual.txt"
diff -u "$OUT/page/expected.txt" "$OUT/page/actual.txt" || { echo "Visual Basic: the example output differs from the page" >&2; exit 1; }
echo "Visual Basic: ok"
