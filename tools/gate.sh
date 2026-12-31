#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export RICEMATH_REPO_TESTS=1

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
# Check the whole list before doing any builds so one run names every missing command.
require_tools() {
  local tool missing=0
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ]
}
require_tool() { require_tools "$@" || exit 1; }
require_target() {
  local installed line target found missing=0
  installed=$(rustup target list --installed) || fail "MISSING TOOL: rustup (cannot list installed Rust targets)"
  for target in "$@"; do
    found=0
    while IFS= read -r line; do
      if [ "$line" = "$target" ]; then found=1; break; fi
    done <<< "$installed"
    if [ "$found" -eq 0 ]; then
      printf 'MISSING TOOL: %s\n' "$target" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ]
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

# Collect command, target, module and component prerequisites before running any checks.
require_prerequisites() {
  local missing=0 PY_INC MSRV
  require_tools "$@" || return 1
  require_target aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu || missing=1
  perl -MTest2::V0 -e1 >/dev/null 2>&1 || { printf 'MISSING TOOL: Test2::V0\n' >&2; missing=1; }
  PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])') || { printf 'MISSING TOOL: Python sysconfig\n' >&2; missing=1; }
  [ -f "$PY_INC/Python.h" ] || { printf 'MISSING TOOL: Python.h\n' >&2; missing=1; }
  if ! Rscript -e 'library(testthat)' >/dev/null 2>&1 && [ -d "$HOME/.local/rlang/lib/R/library/testthat" ]; then
    export R_LIBS="$HOME/.local/rlang/lib/R/library${R_LIBS:+:$R_LIBS}"
  fi
  Rscript -e 'library(testthat)' >/dev/null 2>&1 || { printf 'MISSING TOOL: R package testthat\n' >&2; missing=1; }
  python3 -c 'import pytest' >/dev/null 2>&1 || { printf 'MISSING TOOL: pytest\n' >&2; missing=1; }
  [ -d /usr/aarch64-linux-gnu ] || { printf 'MISSING TOOL: aarch64 sysroot\n' >&2; missing=1; }
  [ -f /usr/share/gpr/aunit.gpr ] || { printf 'MISSING TOOL: AUnit\n' >&2; missing=1; }
  [ -d "$JS_TOOLS/node_modules/@types/node" ] || { printf 'MISSING TOOL: @types/node\n' >&2; missing=1; }
  [ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || { printf 'MISSING TOOL: typescript-eslint\n' >&2; missing=1; }
  cargo fmt --version >/dev/null 2>&1 || { printf 'MISSING TOOL: rustfmt\n' >&2; missing=1; }
  cargo clippy --version >/dev/null 2>&1 || { printf 'MISSING TOOL: clippy\n' >&2; missing=1; }
  MSRV=$(sed -n 's/^rust-version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "${BASH_SOURCE[0]%/*}/../Cargo.toml" | head -n 1)
  [ -n "$MSRV" ] || fail "Cargo.toml has no rust-version"
  rustup toolchain list | awk '{print $1}' | grep -Eq "^${MSRV}(\.[0-9]+)?-" || { printf 'MISSING TOOL: Rust toolchain %s\n' "$MSRV" >&2; missing=1; }
  [ "$missing" -eq 0 ]
}
require_prerequisites aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint maturin mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 qemu-aarch64 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc cobc dotnet eslint gnatcheck gnatformat gnatprove gprbuild jar java javac javadoc kotlinc php podchecker prettier pyright swift gofmt git nm pkg-config bash sh sed awk grep head dirname find sort cmp diff cat cp mkdir mktemp chmod touch tee readlink env uname tar tr cut wc tail make || exit 1

cd "$(dirname "$0")/.."
MSRV=$(sed -n 's/^rust-version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
workflow_actions_pinned .github/workflows

step "Python wheels workflow: py-v tag trigger, publish job, trusted publishing, version check"
python3 -I - <<'PY_WHEELS'
from pathlib import Path
import re


def require(condition, message):
    if not condition:
        raise SystemExit("wheels.yml: " + message)


text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
lines = text.splitlines()
require(re.search(r'^\s*tags:\s*\["py-v\*"\]\s*$', text, re.MULTILINE) is not None, "trigger must be tags py-v*")
require(re.search(r'"v\*"|\'v\*\'|- v\*\s*$', text, re.MULTILINE) is None, "no v* tag trigger allowed")
require(re.search(r"^\s*workflow_dispatch:\s*$", text, re.MULTILINE) is not None, "workflow_dispatch trigger missing")
jobs = re.split(r"^  (?=[A-Za-z0-9_-]+:\s*$)", text.split("\njobs:\n", 1)[1], flags=re.MULTILINE)
blocks = {}
for block in jobs:
    if not block.strip():
        continue
    name = block.split(":", 1)[0].strip()
    blocks[name] = block
require("publish" in blocks, "job publish is missing")
require("wheels" in blocks, "build job wheels is missing")
publish = blocks["publish"]
require(re.search(r"^    needs:\s*wheels\s*$", publish, re.MULTILINE) is not None, "publish must need the build job")
require("startsWith(github.ref, 'refs/tags/py-v')" in publish, "publish must run only on refs/tags/py-v")
require("runs-on: ubuntu-24.04" in publish, "publish must run on ubuntu-24.04")
require("url: https://pypi.org/p/pyrmathfinitemath" in publish, "environment url must name pyrmathfinitemath")
require(re.search(r"^      name: pypi\s*$", publish, re.MULTILINE) is not None, "environment must be pypi")
require("pattern: wheels-*" in publish and "merge-multiple: true" in publish, "publish must download wheels-* merged")
require("python/pyproject.toml" in publish and "tag" in publish, "publish must check the version against the tag")
require("pyrmathfinitemath-" in publish, "publish must check the dist file prefix")
require("pypa/gh-action-pypi-publish@" in publish and "packages-dir: dist" in publish, "publish must use pypa/gh-action-pypi-publish with packages-dir dist")
for extra in ("sdist", "freethreaded"):
    require(extra in blocks, "job " + extra + " is missing")
    require(re.search(r"^          name: extra-", blocks[extra], re.MULTILINE) is not None, "job " + extra + " must name its artifact extra-...")
    require("name: wheels-" not in blocks[extra], "job " + extra + " must not upload wheels-*")
for name, block in blocks.items():
    has_id_token = "id-token: write" in block
    require(has_id_token == (name == "publish"), "id-token: write only in the publish job (job " + name + ")")
for number, line in enumerate(lines, 1):
    if re.search(r"^\s*(-\s*)?uses:", line):
        require(re.search(r"@[0-9a-f]{40} # \S", line) is not None, "uses line %d not pinned to 40 hex" % number)
print("wheels.yml: trigger, publish job, environment, version check and pins OK")
PY_WHEELS

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
from pathlib import Path
import re


def require(condition, message):
    if not condition:
        raise SystemExit(message)


citation = Path("CITATION.cff").read_text(encoding="utf-8")
# Read the seed's scalar fields; no YAML dependency is needed.
def scalar(key):
    values = re.findall(r"^" + re.escape(key) + r":[ \t]*(.*)$", citation, re.MULTILINE)
    require(len(values) == 1, "CITATION.cff requires one " + key)
    value = values[0].strip()
    return json.loads(value) if value.startswith('"') else value


for key in ("orcid", "doi", "date-released"):
    values = re.findall(r"^[ \t]*(?:-[ \t]+)?" + key + r":[ \t]*(.*)$", citation, re.MULTILINE)
    require(all(value.strip() == '""' for value in values), "CITATION.cff " + key + " must be empty")
require(scalar("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
title = scalar("title")
require(isinstance(title, str) and bool(title), "CITATION.cff title must be nonempty")
require(scalar("license") == "MIT OR Apache-2.0", "CITATION.cff license must be MIT OR Apache-2.0")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", ".zenodo.json " + key + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json requires creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY_RELEASE

step "Python package version equals the crate version"
python3 -I - <<'PY_VERSION'
from pathlib import Path
import tomllib


def mismatch(cargo, pyproject):
    crate = tomllib.loads(cargo)["package"]["version"]
    python = tomllib.loads(pyproject)["project"]["version"]
    if crate == python:
        return None
    return "python/pyproject.toml version %s differs from Cargo.toml version %s" % (python, crate)


# Self-test: equal versions pass; a different version fails, in either direction.
cargo = '[package]\nversion = "1.2.3"\n'
assert mismatch(cargo, '[project]\nversion = "1.2.3"\n') is None
assert mismatch(cargo, '[project]\nversion = "1.2.2"\n') is not None
assert mismatch(cargo, '[project]\nversion = "1.2.4"\n') is not None

fault = mismatch(Path("Cargo.toml").read_text(encoding="utf-8"), Path("python/pyproject.toml").read_text(encoding="utf-8"))
if fault:
    raise SystemExit(fault)
PY_VERSION

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import tarfile
import tempfile

# Paths outside the allowed set that a test or build reads (Cargo.toml include list).
EXTRA = ()
TOP = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
       "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000

PATCH = ["--config", 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"']
run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"] + PATCH, capture_output=True, text=True)
if run.returncode != 0:
    raise SystemExit("crates.io package: cargo package --list failed (exit %d): %s" % (run.returncode, run.stderr.strip()))
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if not (path in TOP or path in EXTRA or path.startswith(("src/", "tests/", "examples/", "benches/"))):
        raise SystemExit("crates.io package: path not allowed in the package: " + path)
for path in REQUIRED:
    if path not in paths:
        raise SystemExit("crates.io package: required file missing from the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    raise SystemExit("crates.io package: archive is %d bytes, more than %d" % (size, LIMIT))
print("crates.io package: %d files, archive %d bytes" % (len(paths), size))
PY_PACKAGE

step "crates.io package: tests run on the unpacked package, with no python3, node or git"
python3 -I - <<'PY_UNPACK'
import os
import re
import shutil
import subprocess
import sys
import tempfile

repo = os.getcwd()
patch = ["--config", 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"']
run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline"] + patch, capture_output=True, text=True)
if run.returncode != 0:
    raise SystemExit("unpacked package: cargo package failed: " + run.stderr.strip())
crates = [f for f in os.listdir("target/package") if f.startswith("ricemath-finite-math-") and f.endswith(".crate")]
crates.sort(key=lambda f: os.path.getmtime(os.path.join("target/package", f)))
if not crates:
    raise SystemExit("unpacked package: no .crate file of ricemath-finite-math")
crate = os.path.join(repo, "target/package", crates[-1])
work = tempfile.mkdtemp(prefix="unpacked-")
try:
    subprocess.run(["tar", "-xzf", crate, "-C", work], check=True)
    unpacked = [d for d in os.listdir(work) if d.startswith("ricemath-finite-math-")]
    if len(unpacked) != 1:
        raise SystemExit("unpacked package: expected one folder, found %r" % unpacked)
    # This copy of the core crate is only for this test: cargo does not use [patch.crates-io] of a package.
    core = os.path.join(work, unpacked[0], "vendor/generated/num-core")
    shutil.copytree(os.path.join(repo, "vendor/generated/num-core"), core)
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bindir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bindir, tool)
        with open(path, "w") as handle:
            handle.write("#!/bin/sh\necho '%s is not available in the package test' >&2\nexit 127\n" % tool)
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bindir
    env.pop("RICEMATH_REPO_TESTS", None)
    env["CARGO_TARGET_DIR"] = os.path.join(repo, "target/package-test")
    env.setdefault("HOME", os.environ.get("HOME", work))
    cargo = shutil.which("cargo")
    # The test binaries hold the folder of the package (CARGO_MANIFEST_DIR) from the build; the folder is new
    # in each run, so remove the earlier build of this package from the shared target folder.
    subprocess.run([cargo, "clean", "--offline", "-p", "ricemath-finite-math", "--config", 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"'], cwd=os.path.join(work, unpacked[0]), env=env, capture_output=True, text=True, check=True)
    cmd = [cargo, "test", "--offline", "-j", "2", "--config", 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"']
    result = subprocess.run(cmd, cwd=os.path.join(work, unpacked[0]), env=env, capture_output=True, text=True)
    if result.returncode != 0:
        sys.stdout.write(result.stdout[-20000:])
        sys.stdout.write(result.stderr[-20000:])
        raise SystemExit("unpacked package: cargo test failed (exit %d)" % result.returncode)
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout))
    print("unpacked package: %d tests passed" % total)
    if total == 0:
        raise SystemExit("unpacked package: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_UNPACK

step "no retired macOS runner in a workflow file (standard-library check)"
python3 -I tools/check_runners.py --self-test
python3 -I tools/check_runners.py

step "workflow action pins are full 40-hex commits, none is the retired pypi-publish pin (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm workflow: tag npm-v* publishes from environment npm, a manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "user pages: plain words, footer and banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "user-facing text has no plan rows, task names or task rows (standard-library check, self-test first)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "each public function has a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "sources and methods of the public functions (standard-library check and its tests)"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check

step "NOTICE has the licence texts of the compiled crates (third_party_notices --check)"
python3 -I tools/third_party_notices.py --check

step "wheel, npm package and C archive ship NOTICE, LICENSE-MIT and LICENSE-APACHE"
python3 -I - <<'PY_NOTICE_COPIES'
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit("notice copies: " + message)


wheels = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
require("bash tools/python/build_sdist.sh sdist-out" in wheels, "wheels.yml must build the source package with build_sdist.sh")
require("cp LICENSE-MIT LICENSE-APACHE NOTICE python/" not in wheels, "wheels.yml must not copy licence files into python/")
npm = Path("wasm/build-npm.sh").read_text(encoding="utf-8")
require('for f in LICENSE-MIT LICENSE-APACHE NOTICE; do' in npm, "wasm/build-npm.sh must copy NOTICE")
package = Path("wasm/js/package.json").read_text(encoding="utf-8")
require('"NOTICE"' in package, "wasm/js/package.json must list NOTICE in files")
release = Path(".github/workflows/c-release.yml").read_text(encoding="utf-8")
require('cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"' in release, "c-release.yml must copy NOTICE")
print("notice copies: wheel, npm package and C archive name NOTICE")
PY_NOTICE_COPIES

step "public functions have Usage, Examples, See also and Errors rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings


step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "No C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
js_files=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$js_files" ]; then echo "No JavaScript files"
else
  for f in $js_files; do node --check "$f"; done
  if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
fi
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo check at the minimum Rust version (rust-version in Cargo.toml)"
RUSTUP_TOOLCHAIN="$MSRV" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
echo "msrv: cargo check ran with Rust $MSRV"

step "R: generated files match the C header"
python3 -I r/tools/gen.py --check

step "R: C glue lint"
R_INC="$(R RHOME)/include"
[ -f "$R_INC/R.h" ] || R_INC=/usr/share/R/include
gcc -std=gnu99 -Wall -Wextra -Wshadow -Werror -Wno-cast-function-type -isystem "$R_INC" -Icapi/include -fsyntax-only r/src/wrappers.c

step "R: package build, install, testthat tests, example (r/)"
bash r/build.sh

step "cargo test"
cargo test --offline --locked $J --workspace

step "Ada uncertainty coverage (header against ada/)"
cargo test --offline --locked $J --test ada_uncertain_coverage

step "validation report matches committed measurements"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-finite-math --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-finite-math --features simd
cargo build --offline --locked $J -p ricemath-finite-math --no-default-features --features simd

step "SIMD: batch and product tests with the scalar kernel forced"
RICEMATH_FINITE_MATH_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-finite-math --features simd --test batch --test batch_kernels --test matrix --test markov

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
cargo clippy --offline --locked $J -p ricemath-finite-math --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
cargo build --offline --locked $J -p ricemath-finite-math --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu

step "SIMD: aarch64 batch tests under qemu-user"
# Optimize the test profile so existing product tests fit the QEMU time budget.
CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-finite-math --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels --test matrix --test markov

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-finite-math-capi
mkdir -p target/capi

step "C library: header equals exports"
python3 -I tools/test_check_c_exports.py
python3 -I tools/check_c_exports.py target/release/libricemath_finite_math_capi.a capi/include/ricemath_finite_math.h capi/include/ricemath_finite_math_uncertain.h

step "Basics: self-test and check"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file"
SBOM_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-finite-math-capi "$SBOM_DIR/capi.cdx.json"
mkdir -p "$SBOM_DIR/pkg/include" "$SBOM_DIR/pkg/lib"
cp capi/include/*.h "$SBOM_DIR/pkg/include/"
cp target/release/libricemath_finite_math_capi.so "$SBOM_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$SBOM_DIR/pkg" ricemath_finite_math_capi
PKG_CONFIG_PATH="$SBOM_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_finite_math_capi
cc -std=c99 $(PKG_CONFIG_PATH="$SBOM_DIR/pkg/lib/pkgconfig" pkg-config --cflags ricemath_finite_math_capi) capi/examples/example.c $(PKG_CONFIG_PATH="$SBOM_DIR/pkg/lib/pkgconfig" pkg-config --libs ricemath_finite_math_capi) -o "$SBOM_DIR/example"
LD_LIBRARY_PATH="$SBOM_DIR/pkg/lib" "$SBOM_DIR/example" >/dev/null

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: linear programming C99 test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/simplex.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/simplex
target/capi/simplex

step "C library: optional uncertainty header, C99 test and C++11 syntax"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/propagate.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/propagate
target/capi/propagate
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/measured.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/measured
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/dated.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/dated
target/capi/dated tests/fixtures/dated.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/bonds.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/bonds
target/capi/bonds
target/capi/measured
printf '#include "ricemath_finite_math_uncertain.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: header is valid C++11"
printf '#include "ricemath_finite_math.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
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
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/bonds.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/bonds-example
awk '/^<!-- expected output of capi\/examples\/bonds.c -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/c-api.md > target/capi/bonds-example.expected
test -s target/capi/bonds-example.expected
target/capi/bonds-example | diff -u target/capi/bonds-example.expected -

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-finite-math-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_finite_math_wasm.wasm target/wasm/ricemath_finite_math_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_finite_math_wasm.wasm
python3 tools/wasm/gen_dts.py --check
node wasm/tests/measured.mjs target/wasm/ricemath_finite_math_wasm.wasm tests/data/uncertain_reference.tsv
node wasm/tests/bonds.mjs target/wasm/ricemath_finite_math_wasm.wasm tests/fixtures/bonds.tsv tests/fixtures/daycount.tsv
node wasm/tests/dated.mjs target/wasm/ricemath_finite_math_wasm.wasm tests/fixtures/dated.tsv
node wasm/tests/whole_task.mjs target/wasm/ricemath_finite_math_wasm.wasm
node wasm/tests/lp_exact.mjs target/wasm/ricemath_finite_math_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-finite-math-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_finite_math_wasm.wasm < target/wasm/fixture_results.tsv
node wasm/tests/fresh.mjs target/wasm/ricemath_finite_math_wasm.wasm target/sverif/fresh_rust.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_finite_math_wasm.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "WebAssembly: npm page wasm/js/README.md, example and links"
node --test wasm/tests/readme.mjs

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/${f##*/}" || fail "go fixture copy differs: $f and tests/fixtures/${f##*/}"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  [ -z "$out" ] || { echo "$tool lists files:"; echo "$out"; exit 1; }
done

step "Go: staticcheck and golangci-lint"
mkdir -p target/cache
xcache="$PWD/target/cache"
(cd go && XDG_CACHE_HOME="$xcache" staticcheck -tags ricemath_capi ./...)
(cd go && XDG_CACHE_HOME="$xcache" golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
gotmp=$(mktemp -d)
git archive --format=tar HEAD go > "$gotmp/source.tar"
tar -xf "$gotmp/source.tar" -C "$gotmp"
(
  cd "$gotmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/finite-math
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$gotmp"

# The gnatcheck tool is installed outside the default PATH; put it first when the folder exists.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
# The installed AUnit project is found with no extra path other than /usr/share/gpr.
GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
export GPR_PROJECT_PATH

step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -j2 -q -P ada/ricemath_finite_math.gpr
else
  fail "MISSING TOOL: gprbuild"
fi

step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1 && command -v gprbuild >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_finite_math.gpr
else
  fail "MISSING TOOL: gnatformat"
fi

step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1 && command -v gprbuild >/dev/null 2>&1; then
  # gnatcheck -q prints nothing on a finding; its findings are in gnatcheck.out in the object folder.
  # The object folder is relative to the project file (ada/) unless RICEMATH_ADA_OBJ is absolute.
  gnat_obj="${RICEMATH_ADA_OBJ:-../target/ada}"
  case "$gnat_obj" in /*) ;; *) gnat_obj="ada/$gnat_obj" ;; esac
  gnat_out="$gnat_obj/lib/gnatcheck.out"
  rm -f "$gnat_out"
  gnat_rc=0
  gnat_text=$(gnatcheck -q -P ada/ricemath_finite_math.gpr -rules -from="$PWD/ada/gnatcheck.rules" 2>&1) || gnat_rc=$?
  if [ "$gnat_rc" -ne 0 ]; then
    gnat_found=0
    if [ -f "$gnat_out" ]; then
      while IFS= read -r gnat_line; do
        printf '%s\n' "$gnat_line"
        gnat_found=1
      done < <(grep -E '^[^[:space:]].*:[0-9]+:[0-9]+:' "$gnat_out" || true)
    fi
    if [ "$gnat_found" -eq 0 ]; then
      echo "gnatcheck: no finding with file, line and column in $gnat_out"
      [ -n "$gnat_text" ] && printf '%s\n' "$gnat_text"
    fi
    fail "gnatcheck reported findings (exit $gnat_rc); see the lines above"
  fi
else
  fail "MISSING TOOL: gnatcheck"
fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gnatprove >/dev/null 2>&1 && command -v gprbuild >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_finite_math.gpr --level=2 --mode=silver --warnings=error --checks-as-errors=on -j2 --report=fail \
    --subdirs=prove
else
  fail "MISSING TOOL: gnatprove"
fi

step "Ada: AUnit tests, Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1; then
  [ -f /usr/share/gpr/aunit.gpr ] || fail "MISSING TOOL: AUnit"
  gprbuild -j2 -q -P ada/tests/ricemath_tests.gpr
  (cd ada/tests && ../../target/ada/tests/test_runner)
  (cd ada/tests && ../../target/ada/tests/measured_checks)
  (cd ada/tests && ../../target/ada/tests/bonds_checks)
  (cd ada/tests && ../../target/ada/tests/dated_checks)
else
  fail "MISSING TOOL: gprbuild to run AUnit tests"
fi

step "Ada: no 'Epsilon attribute in ada/ (use 'Model_Epsilon)"
ada_eps_hits=$(grep -rnIiE "'epsilon\b" ada/ || true)
if [ -n "$ada_eps_hits" ]; then
  printf '%s\n' "$ada_eps_hits" >&2
  fail "Ada: the attribute 'Epsilon is used at the file:line shown above; use 'Model_Epsilon"
fi
echo "OK: no 'Epsilon attribute in ada/"

step "Python: ruff check and ruff format --check (python/)"
# Payment APIs require six arguments; tests intentionally have no __init__.py.
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-finite-math-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" RICEMATH_FINITE_MATH_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: first-steps notebook is up to date and its stored outputs agree with the package"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" python3 -I tools/gen_notebook.py --check
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" python3 -I tools/check_notebook.py --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" python3 -I tools/check_notebook.py

step "Python: public types are complete (pyright --verifytypes, 100 percent)"
command -v pyright >/dev/null 2>&1 || fail "MISSING TOOL: pyright"
PYTHONPATH=python pyright --verifytypes pyrmathfinitemath --ignoreexternal || fail "pyright --verifytypes: public names of pyrmathfinitemath are not fully typed"
step "Python: wheel build (maturin, pyo3 module), install and replay"
if command -v maturin >/dev/null 2>&1; then
  python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/wheels", "target/wheel-venv", "target/wheel-run")]'
  bash tools/python/stage_licences.sh
  (cd python && CARGO_TARGET_DIR="$OLDPWD/target/pyo3" maturin build --offline --locked --release $J -i python3 -o "$OLDPWD/target/wheels")
  python3 -I tools/python/check_wheel_licences.py target/wheels
  python3 -I - <<'WHEEL_CHECK'
import pathlib, zipfile
wheels = sorted(pathlib.Path("target/wheels").glob("*.whl"))
names = [w.name for w in wheels]
assert len(wheels) == 1, f"expected exactly one wheel, found {names}"
name = names[0]
assert name.startswith("pyrmathfinitemath-0.1.2-cp311-abi3-"), name
members = zipfile.ZipFile(wheels[0]).namelist()
native = [m for m in members if m.startswith("pyrmathfinitemath/_native_pyo3") and m.endswith((".so", ".pyd"))]
assert native, f"{name} holds no pyrmathfinitemath/_native_pyo3 module"
assert "pyrmathfinitemath/_native.py" in members, f"{name} holds no ctypes layer"
print("wheel:", name, "module:", ", ".join(native))
WHEEL_CHECK
  python3 -m venv --system-site-packages --without-pip target/wheel-venv
  target/wheel-venv/bin/python -m pip install --no-deps --no-index --quiet target/wheels/pyrmathfinitemath-0.1.2-cp311-abi3-*.whl
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_FINITE_MATH_LIB PYTHONPATH
    "$OLDPWD/target/wheel-venv/bin/python" -I -c 'import pyrmathfinitemath as p, pathlib; m = p._native_pyo3; assert m is not None and p.FiniteMathError is m.FiniteMathError, "pyo3 module not in use"; f = pathlib.Path(m.__file__); assert "wheel-venv" in str(f), f; print("compiled module in use:", f.name)'
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir=. "$OLDPWD/python/pyo3/tests/test_replay.py"
  )
else
  # The wheel step must run: a missing maturin fails the gate.
  echo "MISSING TOOL: maturin" >&2
  exit 1
fi


step "Python: source package (sdist) contents, install without a built C library, free-threaded check"
python3 -I tools/gen_keep.py --check
if command -v maturin >/dev/null 2>&1; then
  python3 -c 'import shutil; shutil.rmtree("target/sdist", ignore_errors=True)'
  CARGO_TARGET_DIR="$PWD/target/pyo3" bash tools/python/build_sdist.sh target/sdist
  python3 -I - <<'SDIST_CHECK'
import pathlib, tarfile
archives = sorted(pathlib.Path("target/sdist").glob("*.tar.gz"))
assert len(archives) == 1, f"expected exactly one source package, found {archives}"
names = tarfile.open(archives[0]).getnames()
root = names[0].split("/")[0]
rel = [n[len(root) + 1:] for n in names if n.startswith(root + "/")]
for need in ("Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "src/lib.rs", "capi/src/lib.rs",
             "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs", "python/pyo3/Cargo.lock"):
    assert need in rel, f"source package lacks {need}"
bad = [n for n in rel if n.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
assert not bad, f"source package holds built files: {bad}"
print("sdist:", archives[0].name, len(rel), "files, no built library")
SDIST_CHECK
  bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv
else
  echo "MISSING TOOL: maturin" >&2
  exit 1
fi
(cd python/pyo3 && CARGO_TARGET_DIR="$OLDPWD/target/pyo3" cargo check --offline --locked --no-default-features --features free-threaded)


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
if perl_files | xargs grep -nE '##[[:space:]]*no critic' | grep -vE '## *no critic \([A-Za-z:]+::[A-Za-z]+(, *[A-Za-z:]+::[A-Za-z]+)*\) -- .+'; then
  echo "a '## no critic' line needs a named policy and ' -- ' reason"; exit 1
fi
perl_files | xargs perlcritic --profile perl/.perlcriticrc --severity 3

step "Perl: perltidy -st shows no change"
while IFS= read -r f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(perl_files)

step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball (copy, distcheck, dist, unpack outside the repository, make test)"
(
  src_tmp="$(mktemp -d)"
  out_tmp="$(mktemp -d)"
  trap 'python3 -c "import shutil,sys; [shutil.rmtree(p, ignore_errors=True) for p in sys.argv[1:]]" "$src_tmp" "$out_tmp"' EXIT
  python3 -c 'import shutil,sys; shutil.copytree(sys.argv[1], sys.argv[2], dirs_exist_ok=True)' perl "$src_tmp"
  (cd "$src_tmp" && perl Makefile.PL && make distcheck && make dist)
  tar -xzf "$src_tmp/Math-RiceMath-FiniteMath-v0.1.2.tar.gz" -C "$out_tmp"
  (cd "$out_tmp/Math-RiceMath-FiniteMath-v0.1.2" && perl Makefile.PL && make test)
)

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
(
  export CARGO_TARGET_DIR="$PWD/target/pyo3"
  cargo fmt --manifest-path python/pyo3/Cargo.toml --check
  cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
  cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
  python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/pyo3/wheels", "target/pyo3/site")]'
  bash tools/python/stage_licences.sh
  (cd python && maturin build --offline --locked --release $J -i python3 -o "$CARGO_TARGET_DIR/wheels")
  python3 -I tools/python/check_wheel_licences.py "$CARGO_TARGET_DIR/wheels"
  python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
  PYTHONPATH="$PWD/target/pyo3/site" PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" RICEMATH_FINITE_MATH_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
)

step "Fortran and XLL: every C function is in the folder or has a named reason"
python3 -I tools/check_language_coverage.py

step "Fortran: generated files match the C header"
python3 -I fortran/tools/gen.py --check

step "Fortran: module build, fpm tests, example (fortran/)"
bash fortran/build.sh

if [ -d cobol ]; then
  step "COBOL: generated files match the C header"
  python3 -I cobol/tools/gen.py --check
  if command -v cobc >/dev/null 2>&1; then
    step "COBOL: -U entries, reference table, example (cobol/)"
    bash cobol/build.sh
  else
    fail "MISSING TOOL: cobc"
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
mh_style --single matlab/
mh_lint --single matlab/
mh_metric --single --ci matlab/

step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
MATLAB_W="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
gcc -std=c99 $MATLAB_W -fanalyzer $MATLAB_INC -isystem "$(mkoctfile -p OCTINCLUDEDIR)" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_W $MATLAB_INC -isystem "$(mkoctfile -p OCTINCLUDEDIR)"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC -i "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-finite-math-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_finitemath_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-finite-math-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FINITE_MATH_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then echo "Absent file: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs functions-json --check
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "MISSING TOOL: @types/node"
tsc --noEmit --strict --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --target ES2022 --module NodeNext --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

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
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "MISSING TOOL: typescript-eslint"
require_tool eslint
require_tool prettier
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ] || [ ! -f excel/tools/addin.mjs ]; then
  echo "Absent file: excel/manifest.xml or excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs check-manifest
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_FINITE_MATH_WASM="$PWD/target/wasm/ricemath_finite_math_wasm.wasm" RICEMATH_FINITE_MATH_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then echo "Absent file: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs build target/excel/dist
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-finite-math-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-finite-math-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:-"-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"}
XLL_LIB="target/$XLL_TARGET/release/libricemath_finite_math_capi.a"
$XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_finitemath.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYSTEM=$($XLL_CC -print-sysroot)/mingw/include
if [ ! -d "$XLL_SYSTEM" ]; then XLL_SYSTEM=/usr/x86_64-w64-mingw32/include; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_SYSTEM" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
mkdir -p target/xll/runtime
chmod 700 target/xll/runtime
cargo run --offline --locked $J --quiet -p ricemath-finite-math-wasm --example fixture_results > target/xll/fixture_results.tsv
XDG_RUNTIME_DIR="$PWD/target/xll/runtime" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_finitemath.xll target/xll/fixture_results.tsv tests/fixtures tests/data/uncertain_reference.tsv

step "Java: javac -Xlint:all -Werror (java/)"
for tool in java javac javadoc jar; do
  require_tool "$tool"
done
JAVA_OUT=target/java
mkdir -p "$JAVA_OUT/classes" "$JAVA_OUT/test" "$JAVA_OUT/examples"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
JAVA_LIB="$PWD/target/release/libricemath_finite_math_capi.so"
[ -f "$JAVA_LIB" ] || fail "the C library $JAVA_LIB was not built"
javac --release 22 -Xlint:all -Werror -encoding UTF-8 -d "$JAVA_OUT/classes" $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -encoding UTF-8 -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/test" $(find java/src/test/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -encoding UTF-8 -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/examples" java/examples/Example.java
step "Java: tests (replay, coverage, errors, 4 threads, loader)"
for t in $(cd java/src/test/java && find . -name '*Test.java' | sed 's|^\./||; s|\.java$||; s|/|.|g' | sort); do
  [[ "$t" == com.ricemath.finitemath.JarTest ]] && continue
  echo "java test $t"
  java --enable-native-access=ALL-UNNAMED -Dricemath.finite-math.lib="$JAVA_LIB" -cp "$JAVA_OUT/classes:$JAVA_OUT/test" "$t"
done
step "Java: jar replay without library overrides, and extraction cleanup"
JAVA_PLATFORM=$(java -XshowSettings:properties -version 2>&1 | python3 -c '
import re, sys
text = sys.stdin.read()
os_name = re.search(r"os.name = (.+)", text).group(1).strip().lower()
arch = re.search(r"os.arch = (.+)", text).group(1).strip().lower()
os_name = "macos" if os_name in ("mac os x", "darwin") else "windows" if os_name.startswith("windows") else os_name
arch = {"amd64": "x86_64", "arm64": "aarch64"}.get(arch, arch)
print(os_name + "-" + arch)
')
mkdir -p "$JAVA_OUT/resources/native/$JAVA_PLATFORM"
cp "$JAVA_LIB" "$JAVA_OUT/resources/native/$JAVA_PLATFORM/"
jar --create --file "$JAVA_OUT/ricemath-finite-math.jar" -C "$JAVA_OUT/classes" . -C "$JAVA_OUT/resources" .
for t in ReplayTest JarTest; do
  env -u RICEMATH_FINITE_MATH_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
    java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$JAVA_OUT/ricemath-finite-math.jar:$JAVA_OUT/test" "com.ricemath.finitemath.$t"
done
step "Java: the example of java/README.md runs"
java --enable-native-access=ALL-UNNAMED -Dricemath.finite-math.lib="$JAVA_LIB" -cp "$JAVA_OUT/classes:$JAVA_OUT/examples" Example > "$JAVA_OUT/example.out"
grep -qF "$(head -n 1 "$JAVA_OUT/example.out")" java/README.md || fail "java/README.md does not show the output of the example"
step "Java: javadoc -Xdoclint:all, no warning"
javadoc -Xdoclint:all -Werror -quiet --release 22 -encoding UTF-8 -d "$JAVA_OUT/doc" $(find java/src/main/java -name '*.java' | sort)

step "C#: dotnet build (no package source), format, tests (csharp/)"
require_tool dotnet
CS_OUT=target/csharp
mkdir -p "$CS_OUT"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
CS_LIB="$PWD/target/release/libricemath_finite_math_capi.so"
[ -f "$CS_LIB" ] || fail "the C library $CS_LIB was not built"
dotnet build csharp/tests/RiceMath.FiniteMath.Tests.csproj -c Release -warnaserror --source "$PWD/$CS_OUT/no-package-source" || fail "dotnet build failed"
dotnet format csharp/tests/RiceMath.FiniteMath.Tests.csproj --verify-no-changes --no-restore || fail "dotnet format found changes"
RICEMATH_FINITE_MATH_LIB="$CS_LIB" dotnet "$CS_OUT/bin/RiceMath.FiniteMath.Tests/Release/net10.0/RiceMath.FiniteMath.Tests.dll" || fail "C# tests failed"

step "C#: csharp/pack.sh (pack for this platform, check the package, replay from the local package)"
bash csharp/pack.sh || fail "csharp/pack.sh failed"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

step "Language functions: each language against the C header (self-test, check, exports)"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_finite_math_capi.so

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
