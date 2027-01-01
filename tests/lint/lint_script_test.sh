#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and a false linter.
# The unpacked crate may omit the script; repository checks require every prerequisite.
set -u
root=$(cd "$(dirname "$0")/../.." && pwd)
if [ ! -f "$root/tools/lint.sh" ]; then
    [ "${RICEMATH_REPO_TESTS:-}" != 1 ] || { echo "Missing file: tools/lint.sh" >&2; exit 1; }
    echo "lint script test: tools/lint.sh is absent from this package"
    exit 0
fi
command -v git >/dev/null 2>&1 || { echo "MISSING TOOL: git" >&2; exit 1; }
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/repo" "$tmp/bin" || exit 1
cd "$tmp/repo" || exit 1
mkdir tools capi wasm
cp "$root/tools/lint.sh" tools/lint.sh
echo 'int main(void) { return 0; }' >capi/a.c
echo 'let x = 1;' >wasm/a.js
git init -q . && git config user.email t@example.invalid && git config user.name t
git add -A && git commit -q -m start || exit 1
# The shared branch: a clone sees the first commit as present on origin.
git clone -q "$tmp/repo" "$tmp/work" || exit 1
cd "$tmp/work" || exit 1
git config user.email t@example.invalid && git config user.name t
# A false linter: it fails when the file name has "bad" in it, else it passes.
for tool in cc c++ node tsc; do
    printf '#!/bin/sh\nfor a in "$@"; do case "$a" in *bad*) exit 1 ;; esac; done\nexit 0\n' >"$tmp/bin/$tool"
    chmod +x "$tmp/bin/$tool"
done
run() { PATH="$tmp/bin:$PATH" HOME="$tmp/home" sh tools/lint.sh "$@" 2>&1; }
fail() { echo "lint script test FAILED: $1"; exit 1; }

# A clean branch names no language.
out=$(run) || fail "clean branch exits non-zero: $out"
case "$out" in *"is done"*) fail "clean branch lints a language: $out" ;; esac

# A new file that is not in git: only this language.
echo 'let y = 2;' >wasm/b.js
out=$(run) || fail "wasm change exits non-zero: $out"
case "$out" in *"lint: wasm is done"*) ;; *) fail "wasm not linted: $out" ;; esac
case "$out" in *capi*) fail "capi linted for a wasm change: $out" ;; esac

# A finding: exit 1 and the language name.
echo 'let z = 3;' >wasm/bad.js
git add -A
out=$(run)
[ $? -eq 1 ] || fail "finding does not exit 1"
case "$out" in *"lint: wasm has findings"*) ;; *) fail "finding does not name wasm: $out" ;; esac

# A missing tool is an error, not a skip.
out=$(PATH="$tmp/empty" HOME="$tmp/home" /bin/sh tools/lint.sh wasm 2>&1)
[ $? -eq 1 ] || fail "missing tool does not exit 1"
echo "lint script test passed"
