"""Check lint standard v1 using only the Python standard library."""

import argparse
import collections
import io
import json
import re
import shutil
import subprocess
import tempfile
import tokenize
import tomllib
from pathlib import Path

RUST = {
    "rust_2018_idioms": {"level": "deny", "priority": -1},
    "missing_docs": "deny",
    "missing_debug_implementations": "deny",
    "unreachable_pub": "deny",
    "trivial_casts": "deny",
    "trivial_numeric_casts": "deny",
    "unused_qualifications": "deny",
    "unsafe_op_in_unsafe_fn": "deny",
}
CLIPPY = {
    "all": {"level": "deny", "priority": -1},
    "pedantic": {"level": "deny", "priority": -1},
    "many_single_char_names": "allow",
    "allow_attributes": "deny",
    "allow_attributes_without_reason": "deny",
    "cognitive_complexity": "deny",
    "dbg_macro": "deny",
    "expect_used": "deny",
    "float_cmp_const": "deny",
    "indexing_slicing": "deny",
    "lossy_float_literal": "deny",
    "multiple_unsafe_ops_per_block": "deny",
    "panic": "deny",
    "print_stderr": "deny",
    "print_stdout": "deny",
    "std_instead_of_core": "deny",
    "todo": "deny",
    "undocumented_unsafe_blocks": "deny",
    "unimplemented": "deny",
    "unreachable": "deny",
    "unwrap_used": "deny",
}
TEXTS = {
    ".cargo/config.toml": '[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n',
    "tools/lint/clippy.toml": "cognitive-complexity-threshold = 20\ntoo-many-lines-threshold = 80\ntoo-many-arguments-threshold = 8\nallow-unwrap-in-tests = true\nallow-expect-in-tests = true\nallow-panic-in-tests = true\nallow-indexing-slicing-in-tests = true\nallow-print-in-tests = true\n",
    "tools/lint/ruff.toml": 'line-length = 100\n\n[lint]\nselect = ["ALL"]\nignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]\n',
    "tools/lint/clang-tidy.yaml": "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\nWarningsAsErrors: '*'\nHeaderFilterRegex: 'capi/'\nCheckOptions:\n  readability-function-cognitive-complexity.Threshold: 20\n  readability-function-size.LineThreshold: 80\n",
}
OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}

SKIP = {"target", ".git", "node_modules", ".codegraph"}
ATTR = re.compile(r"#\s*!?\s*\[(.*?)\]", re.DOTALL)
EXPECT = re.compile(r"\bexpect\s*\((.*?)\)", re.DOTALL)
REASON = re.compile(r'reason\s*=\s*"')
MARKER = re.compile(r"\bNOLINT(?:NEXTLINE)?\b|cppcheck-suppress|//\s*nolint:")


def files(root):
    """Yield repository files without descending into build directories."""
    for path in sorted(root.iterdir()):
        if path.name in SKIP or path.is_symlink():
            continue
        if path.is_dir():
            yield from files(path)
        elif path.is_file():
            yield path


def normalized(text):
    """Ignore blank and comment lines in fixed text configurations."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def check(root):
    """Return faults and the number of counted baseline exceptions."""
    faults = []

    def fault(path, message):
        faults.append(f"check_lints: {path}: {message}")

    def load(path):
        return tomllib.loads((root / path).read_text())

    paths = list(files(root))
    cargo = load("Cargo.toml")
    if cargo.get("workspace", {}).get("lints") != {"rust": RUST, "clippy": CLIPPY}:
        fault("Cargo.toml", "workspace lint tables differ from standard v1")
    members = ["Cargo.toml"]
    for member in cargo["workspace"]["members"]:
        members.extend(str(path.relative_to(root)) for path in root.glob(member + "/Cargo.toml"))
    for path in members:
        if load(path).get("lints") != {"workspace": True}:
            fault(path, "must inherit workspace lints without local lint tables")
    if "#![forbid(unsafe_code)]" not in (root / "src/lib.rs").read_text():
        fault("src/lib.rs", "missing forbid(unsafe_code)")
    for path, expected in TEXTS.items():
        if normalized((root / path).read_text()) != normalized(expected):
            fault(path, "configuration differs from standard v1")
    config = json.loads((root / "tools/lint/tsconfig.lint.json").read_text())
    if config != {
        "compilerOptions": OPTIONS,
        "include": ["../../wasm/js/*.js", "../../wasm/js/*.d.ts"],
    }:
        fault("tools/lint/tsconfig.lint.json", "configuration differs from standard v1")
    counts = collections.Counter()
    python = []
    for path in paths:
        relative = path.relative_to(root).as_posix()
        if path.suffix not in {".rs", ".c", ".h", ".cpp", ".js", ".mjs", ".ts", ".py"}:
            continue
        text = path.read_text()
        if path.suffix == ".rs":
            for attribute in ATTR.findall(text):
                if re.search(r"\ballow\s*\(", attribute):
                    fault(relative, "allow attribute is forbidden")
                for body in EXPECT.findall(attribute):
                    if not REASON.search(body):
                        fault(relative, "expect attribute needs a quoted reason")
                    names = body.split("reason", 1)[0]
                    counts[relative] += len([name for name in names.split(",") if name.strip()])
        if path.suffix != ".py":
            counts[relative] += len(MARKER.findall(text))
        else:
            comments = [
                token.string
                for token in tokenize.generate_tokens(io.StringIO(text).readline)
                if token.type == tokenize.COMMENT
            ]
            counts[relative] += sum(len(MARKER.findall(comment)) for comment in comments)
            if any(re.search("#" + r"\s*noqa\b", comment, re.IGNORECASE) for comment in comments):
                fault(relative, "noqa suppression is forbidden")
        if path.suffix == ".py" and path.parts[len(root.parts)] in {"tools", "tests"}:
            python.append(relative)
    baseline = {}
    for line in (root / "tools/lint/baseline.txt").read_text().splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        path, count = line.split()
        if path in baseline or int(count) <= 0:
            fault("tools/lint/baseline.txt", "duplicate or nonpositive entry")
        baseline[path] = int(count)
    if dict(+counts) != baseline:
        for path in sorted(set(counts) | set(baseline)):
            if counts[path] != baseline.get(path, 0):
                fault(path, f"exception count {counts[path]} != baseline {baseline.get(path, 0)}")
    ruff = load("tools/lint/ruff-baseline.toml")
    if (
        set(ruff) != {"extend", "lint"}
        or ruff["extend"] != "ruff.toml"
        or set(ruff["lint"]) != {"extend-per-file-ignores"}
    ):
        fault("tools/lint/ruff-baseline.toml", "unexpected baseline keys")
    ignored = ruff.get("lint", {}).get("extend-per-file-ignores", {})
    expected_pairs = {(path, code) for path, codes in ignored.items() for code in codes}
    if shutil.which("ruff"):
        result = subprocess.run(
            [
                "ruff",
                "check",
                "--config",
                "tools/lint/ruff.toml",
                "--output-format",
                "json",
                *python,
            ],
            cwd=root,
            capture_output=True,
            text=True,
            check=False,
        )
        if result.returncode not in {0, 1}:
            fault("tools/lint/ruff.toml", "ruff execution failed: " + result.stderr.strip())
        else:
            actual_pairs = {
                (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
                for item in json.loads(result.stdout)
            }
            if actual_pairs != expected_pairs:
                fault("tools/lint/ruff-baseline.toml", "ruff (file, code) pairs differ")
    return faults, sum(baseline.values())


def self_test(root):
    """Given a passing copy, reject each required lint policy regression."""
    with tempfile.TemporaryDirectory(prefix="lint-standard-") as directory:
        copy = Path(directory) / "repo"
        shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP), symlinks=True)
        faults, _ = check(copy)
        if faults:
            return ["check_lints: self-test: pristine copy failed", *faults]
        mutations = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: text + "\n#[cfg_attr(test, allow(dead_code))]\nfn probe() {}\n",
            ),
            ("src/lib.rs", lambda text: text + "\n#[expect(dead_code)]\nfn probe() {}\n"),
            ("capi/tests/smoke.c", lambda text: text + "\n// NOLINTNEXTLINE\n"),
            ("tools/check_specs.py", lambda text: text + "\n# " + "noqa\n"),
            ("tools/lint/baseline.txt", lambda text: text + "src/lib.rs 999\n"),
            ("tools/lint/ruff-baseline.toml", lambda text: "unexpected = true\n" + text),
        ]
        for path, mutate in mutations:
            target = copy / path
            original = target.read_text()
            target.write_text(mutate(original))
            if not check(copy)[0]:
                return [f"check_lints: self-test: mutation in {path} was accepted"]
            target.write_text(original)
    return []


def main():
    """Check the checkout, optionally exercising the rejection cases."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    try:
        faults, total = check(root)
        if args.self_test and not faults:
            faults = self_test(root)
    except (OSError, ValueError, KeyError, TypeError) as error:
        faults, total = [f"check_lints: configuration: {error}"], 0
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
