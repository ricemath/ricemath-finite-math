#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
KOTLIN_HOME_LIB="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib"
STDLIB="$KOTLIN_HOME_LIB/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $KOTLIN_HOME_LIB" >&2; exit 1; }
STDLIB="$(readlink -f "$STDLIB")"

echo "== Kotlin: the generated files are up to date =="
python3 tools/gen_kotlin.py --check

echo "== Kotlin: the C library =="
cargo build --release --offline --locked -p ricemath-finite-math-capi
LIB="$PWD/target/release/libricemath_finite_math_capi.so"
[ -f "$LIB" ] || { echo "Kotlin: the C library $LIB was not built" >&2; exit 1; }

OUT=target/kotlin
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"
echo "== Kotlin: build =="
javac --release 22 -encoding UTF-8 -d "$OUT/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" $(find kotlin/src/main/kotlin -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/test" $(find kotlin/src/test/kotlin -name '*.kt' | sort)

CP="$OUT/test:$OUT/classes:$OUT/java:$STDLIB"
run_java() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.finite-math.lib="$LIB" "$@"
}
echo "== Kotlin: tests =="
for t in coverage replay errors page; do
  echo "kotlin test $t"
  run_java -cp "$CP" com.ricemath.finitemath.kotlin.TestMainKt "$t"
done

echo "== Kotlin: the example of the page runs =="
python3 -I - kotlin/README.md "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
section = text.split("## A complete example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)\n```", section, re.DOTALL)
output = re.search(r"```text\n(.*?)\n```", section, re.DOTALL)
if not code or not output:
    sys.exit("kotlin/README.md: the example or its output is missing")
Path(sys.argv[2], "Example.kt").write_text(code.group(1) + "\n")
Path(sys.argv[2], "expected.txt").write_text(output.group(1) + "\n")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/example" "$OUT/example/Example.kt"
run_java -cp "$OUT/example:$CP" ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "Kotlin: the example output differs from the page" >&2; exit 1; }
echo "Kotlin: ok"
