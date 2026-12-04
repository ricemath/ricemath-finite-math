#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed line found=0
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r line; do
    if [ "$line" = "$1" ]; then
      found=1
      break
    fi
  done <<< "$installed"
  if [ "$found" -ne 1 ]; then
    fail "required Rust target $1 is not installed (rustup target add $1)"
  fi
}
# Each uses: line is OWNER/REPO[/PATH]@<40 hex> # TAG. No workflow file passes.
workflow_actions_pinned() {
  local dir="$1" f line pin
  [ -d "$dir" ] || return 0
  pin='^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]*[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)?@[0-9a-f]{40} # [^[:space:]].*$'
  for f in "$dir"/*.yml; do
    [ -f "$f" ] || return 0
    while IFS= read -r line; do
      case "$line" in
        *uses:*) [[ "$line" =~ $pin ]] || fail "unpinned workflow action: $line" ;;
      esac
    done < "$f"
  done
}
# end workflow_actions_pinned

for tool in aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint maturin mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 qemu-aarch64 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])')
[ -f "$PY_INC/Python.h" ] || fail "required Python header Python.h is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
[ -d /usr/aarch64-linux-gnu ] || fail "required sysroot /usr/aarch64-linux-gnu is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
workflow_actions_pinned .github/workflows

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function has a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have Usage, Examples, See also and Errors rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings


have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do have node && node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed measurements"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-finite-math --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-finite-math --features simd
cargo build --offline --locked $J -p ricemath-finite-math --no-default-features --features simd

step "SIMD: batch and product tests with the scalar kernel forced"
RICEMATH_FINITE_MATH_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-finite-math --features simd --test batch --test batch_kernels --test matrix --test markov

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
if rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
  cargo clippy --offline --locked $J -p ricemath-finite-math --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
  cargo build --offline --locked $J -p ricemath-finite-math --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu
else
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed"
fi

step "SIMD: aarch64 batch tests under qemu-user"
QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64 || true)
if ! rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed; aarch64 tests under qemu-user"
elif [ -z "$QEMU" ]; then
  echo "SKIPPED: qemu-aarch64 is not installed; aarch64 tests under qemu-user"
elif ! command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
  echo "SKIPPED: aarch64-linux-gnu-gcc is not installed; aarch64 tests under qemu-user"
elif [ ! -d /usr/aarch64-linux-gnu ]; then
  echo "SKIPPED: sysroot /usr/aarch64-linux-gnu is missing; aarch64 tests under qemu-user"
else
  # Optimize the test profile so existing product tests fit the QEMU time budget.
  CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-finite-math --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels --test matrix --test markov
fi

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-finite-math-capi
mkdir -p target/capi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi

step "C library: header is valid C++11"
if command -v c++ >/dev/null 2>&1; then
  printf '#include "ricemath_finite_math.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -
else
  echo "SKIPPED: c++ is not installed; C library header check"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_finite_math_capi -lm -o target/capi/example-shared
  awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marked = 1; next }
       marked && /^```text$/ { block = 1; next }
       block && /^```$/ { exit }
       block { print }' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.actual
  diff -u target/capi/example.expected target/capi/example.actual
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
  diff -u target/capi/example.expected target/capi/example-shared.actual
else
  echo "SKIPPED: cc is not installed; C library example"
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly checks"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly checks"
else
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-finite-math-wasm
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_finite_math_wasm.wasm target/wasm/ricemath_finite_math_wasm.wasm
  node wasm/tests/check-types.mjs target/wasm/ricemath_finite_math_wasm.wasm
  cargo run --offline --locked $J --quiet -p ricemath-finite-math-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/ricemath_finite_math_wasm.wasm < target/wasm/fixture_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly example"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/ricemath_finite_math_wasm.wasm > target/wasm/example.actual
  awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marked = 1; next }
       marked && /^```text$/ { block = 1; next }
       block && /^```$/ { exit }
       block { print }' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=

have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }; }
have_tool() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }

step "Go: build, vet, standard library only (go/)"
if have_go "Go build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "Go format checks"; then
  for tool in gofumpt goimports; do
    have_tool "$tool" || continue
    out=$("$tool" -l go)
    [ -z "$out" ] || { echo "$tool lists files:"; echo "$out"; exit 1; }
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "Go lint"; then
  if have_tool staticcheck; then (cd go && staticcheck ./...); fi
  if have_tool golangci-lint; then (cd go && golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "Go tests"; then
  race="-race"; cgo=1
  if ! command -v cc >/dev/null 2>&1; then
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    race=""; cgo=0
  fi
  (cd go && CGO_ENABLED=$cgo go test $race -count=1 ./... && CGO_ENABLED=$cgo go test -run '^$' -bench . -benchtime 1x ./...)
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "Go cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "Python: ruff check and ruff format --check (python/)"
# Payment APIs require six arguments; tests intentionally have no __init__.py.
if have ruff; then ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python; else echo "SKIPPED: ruff is not installed; Python lint"; fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-finite-math-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" RICEMATH_FINITE_MATH_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else echo "SKIPPED: pytest is not installed; Python package tests"; fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
while IFS= read -r f; do
  perl -Iperl/lib -c "$f"
done < <(perl_files)
while IFS= read -r f; do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$out"; exit 1; }
  if printf '%s\n' "$out" | grep -qE '\*\*\* (ERROR|WARNING)'; then echo "$out"; exit 1; fi
done < <(find perl -type f -name '*.pm' | sort)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if perl_files | xargs grep -nE '##[[:space:]]*no critic' | grep -vE '## *no critic \([A-Za-z:]+::[A-Za-z]+\) -- .+'; then
  echo "a '## no critic' line needs a named policy and ' -- ' reason"; exit 1
fi
if command -v perlcritic >/dev/null 2>&1; then
  perl_files | xargs perlcritic --profile perl/.perlcriticrc --severity 3
else echo "SKIPPED: perlcritic is not installed; Perl lint"; fi

step "Perl: perltidy -st shows no change"
if command -v perltidy >/dev/null 2>&1; then
  while IFS= read -r f; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done < <(perl_files)
else echo "SKIPPED: perltidy is not installed; Perl format"; fi

step "Perl: tests under prove"
if perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  prove -I perl/lib -r perl/t
else echo "SKIPPED: Test2::V0 is not installed; Perl tests (Test2::V0)"; fi

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
if ! have python3 >/dev/null; then
  echo "SKIPPED: python3 is not installed; pyo3 package"
else
  PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])')
  if [ ! -f "$PY_INC/Python.h" ]; then
    echo "SKIPPED: Python.h is missing; pyo3 package"
  elif ! have maturin >/dev/null; then
    echo "SKIPPED: maturin is not installed; pyo3 package"
  else
    export CARGO_TARGET_DIR="$PWD/target/pyo3"
    cargo fmt --manifest-path python/pyo3/Cargo.toml --check
    cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
    cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
    python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/pyo3/wheels", "target/pyo3/site")]'
    maturin build --offline --locked --release $J -m python/pyo3/Cargo.toml -i python3 -o target/pyo3/wheels
    python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
    if python3 -c 'import pytest' >/dev/null 2>&1; then
      PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" RICEMATH_FINITE_MATH_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
    else echo "SKIPPED: pytest is not installed; pyo3 package tests"; fi
  fi
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'MATLAB_LINT'
from pathlib import Path
import re
for path in Path('matlab').rglob('*.m'):
    for line in path.read_text().splitlines():
        if 'mh:ignore_style' in line and not re.search(r'mh:ignore_style -- \S', line):
            raise SystemExit(f'{path}: style exception needs a reason')
        if 'pragma Justify' in line and not re.search(r'Justify\(mh_metric, "[^"]+", "[^"\s][^"]*"\);', line):
            raise SystemExit(f'{path}: metric exception needs a reason')
MATLAB_LINT
for tool in mh_style mh_lint; do if have "$tool"; then "$tool" matlab/; fi; done
if have mh_metric; then mh_metric --ci matlab/; fi

step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  MATLAB_W="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
  if have gcc; then gcc -std=c99 $MATLAB_W -fanalyzer $MATLAB_INC -isystem "$(mkoctfile -p OCTINCLUDEDIR)" -c matlab/src/mex_core.c -o /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_W $MATLAB_INC -isystem "$(mkoctfile -p OCTINCLUDEDIR)"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC -i "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if ! have octave || ! have mkoctfile; then
  echo "SKIPPED: MATLAB MEX build and tests require octave and mkoctfile"
else
  cargo build --offline --locked $J --release -p ricemath-finite-math-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_finitemath_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-finite-math-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_FINITE_MATH_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
elif have node; then node excel/tools/addin.mjs functions-json --check; fi

step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --target ES2022 --module NodeNext --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else echo "SKIPPED: @types/node is not installed; Excel test types"; fi
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'EXCEL_LINT'
from pathlib import Path
import re
for path in Path('excel').rglob('*'):
    if path.suffix not in ('.ts', '.js', '.mjs'):
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if 'eslint-disable' in line and not re.fullmatch(
            r'\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*', line
        ):
            raise SystemExit(f'{path}:{number}: eslint-disable needs a named rule and -- reason')
EXCEL_LINT
if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  echo "SKIPPED: typescript-eslint is not installed; Excel eslint"
elif have eslint; then eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests; fi
if have prettier; then prettier --config excel/package.json --check excel; fi

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ] || [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/manifest.xml or excel/tools/addin.mjs is not present"
elif have node; then node excel/tools/addin.mjs check-manifest; fi

step "Excel: custom functions under Node over the wasm module"
if ! have node; then echo "SKIPPED: node is not installed; Excel tests"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; Excel tests"
else
  RICEMATH_FINITE_MATH_WASM="$PWD/target/wasm/ricemath_finite_math_wasm.wasm" RICEMATH_FINITE_MATH_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
elif have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then
    echo "SKIPPED: $XLL_CC is not installed; $1"; return 1
  elif ! rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET"; then
    echo "SKIPPED: rust target $XLL_TARGET is not installed; $1"; return 1
  fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready "XLL static library"; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-finite-math-capi
fi
step "XLL: cross build with -Werror"
if xll_ready "XLL cross build"; then
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-finite-math-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
  NATIVE=${NATIVE:-"-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_finite_math_capi.a"
  $XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_finitemath.xll
  $XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if command -v "$XLL_CC" >/dev/null 2>&1; then
  XLL_SYSTEM=$($XLL_CC -print-sysroot)/mingw/include
  if [ ! -d "$XLL_SYSTEM" ]; then XLL_SYSTEM=/usr/x86_64-w64-mingw32/include; fi
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_SYSTEM" -Icapi/include -Iexcel-xll/src
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
else echo "SKIPPED: $XLL_CC is not installed; XLL lint"; fi
step "XLL: UDF harness under wine"
if xll_ready "XLL harness" && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-finite-math-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_finitemath.xll target/xll/fixture_results.tsv tests/fixtures
fi

printf '\nGATE GREEN\n'
