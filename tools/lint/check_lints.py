"""Check lint standard v1 using only the Python standard library."""

import argparse
import collections
import importlib.util
import io
import json
import re
import shutil
import subprocess
import tempfile
import tokenize
import tomllib
from collections.abc import Iterator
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
    ".cargo/config.toml": ('[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n'),
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\n"
        "too-many-lines-threshold = 80\n"
        "too-many-arguments-threshold = 8\n"
        "allow-unwrap-in-tests = true\n"
        "allow-expect-in-tests = true\n"
        "allow-panic-in-tests = true\n"
        "allow-indexing-slicing-in-tests = true\n"
        "allow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        'extend-exclude = ["docs/sources/"]\n'
        "force-exclude = true\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806",'
        ' "PLR2004", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,"
        "readability-*,-bugprone-easily-swappable-parameters,"
        "-readability-identifier-length,-readability-magic-numbers,"
        "-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,"
        "-cert-err33-c,"
        "-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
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

UNSAFE_POLICY = (
    '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
    '#![cfg_attr(feature = "simd", deny(unsafe_code))]'
)
SIMD_GATE = '#[cfg(feature = "simd")]'

SKIP = {"target", ".git", "node_modules", ".codegraph"}
ATTR = re.compile(r"#\s*!?\s*\[(.*?)\]", re.DOTALL)
EXPECT = re.compile(r"\bexpect\s*\((.*?)\)", re.DOTALL)
REASON = re.compile(r'reason\s*=\s*"')
MARKER = re.compile(r"\bNOLINT(?:NEXTLINE)?\b|cppcheck-suppress|//\s*nolint:")


def files(root: Path) -> Iterator[Path]:
    """Yield repository files without descending into build directories."""
    for path in sorted(root.iterdir()):
        if path.name in SKIP or path.is_symlink():
            continue
        if path.is_dir():
            yield from files(path)
        elif path.is_file():
            yield path


def check_config(root: Path) -> list[str]:
    """Check workspace inheritance and the fixed lint configuration texts."""
    faults = []
    cargo = tomllib.loads((root / "Cargo.toml").read_text())
    if cargo.get("workspace", {}).get("lints") != {"rust": RUST, "clippy": CLIPPY}:
        faults.append("Cargo.toml: workspace lint tables differ from standard v1")
    members = [root / "Cargo.toml"]
    for member in cargo["workspace"]["members"]:
        members.extend(root.glob(member + "/Cargo.toml"))
    faults.extend(
        f"{path.relative_to(root)}: must inherit workspace lints without local tables"
        for path in members
        if tomllib.loads(path.read_text()).get("lints") != {"workspace": True}
    )
    lib = (root / "src/lib.rs").read_text()
    exceptions = [
        (path, attribute)
        for path in (root / "src").rglob("*.rs")
        for attribute in ATTR.finditer(path.read_text())
        if any(
            re.search(r"\bunsafe_code\b", body.split("reason", 1)[0])
            for body in EXPECT.findall(attribute.group())
        )
    ]
    simd_only = (
        len(exceptions) == 1 and exceptions[0][0] == root / "src/lib.rs"
        and lib[:exceptions[0][1].start()].endswith(SIMD_GATE + "\n")
        and re.match(r"\s*mod simd;", lib[exceptions[0][1].end():]) is not None
    )
    if not (
        lib.count(UNSAFE_POLICY) == 1 and simd_only
        and "#![deny(unsafe_code)]" not in lib
        and "#![forbid(unsafe_code)]" not in lib
    ):
        faults.append("src/lib.rs: require default forbid and gated SIMD deny with one exception")
    for path, expected in TEXTS.items():
        # Ignore blank and comment lines while preserving each non-comment line.
        actual, wanted = [
            [
                line.strip()
                for line in text.splitlines()
                if line.strip() and not line.lstrip().startswith("#")
            ]
            for text in ((root / path).read_text(), expected)
        ]
        if actual != wanted:
            faults.append(f"{path}: configuration differs from standard v1")
    config = json.loads((root / "tools/lint/tsconfig.lint.json").read_text())
    if config != {
        "compilerOptions": OPTIONS,
        "include": ["../../wasm/js/*.js", "../../wasm/js/*.d.ts"],
    }:
        faults.append("tools/lint/tsconfig.lint.json: configuration differs from standard v1")
    return faults


def rust_count(text: str, relative: str, faults: list[str]) -> int:
    """Count expected Rust lints and report forbidden or unexplained attributes."""
    count = 0
    for attribute in ATTR.findall(text):
        if re.search(r"\ballow\s*\(", attribute):
            faults.append(f"{relative}: allow attribute is forbidden")
        for body in EXPECT.findall(attribute):
            if not REASON.search(body):
                faults.append(f"{relative}: expect attribute needs a quoted reason")
            names = body.split("reason", 1)[0]
            count += sum(bool(name.strip()) for name in names.split(","))
    return count


def scan(root: Path, faults: list[str]) -> collections.Counter[str]:
    """Count suppression markers in repository sources."""
    counts: collections.Counter[str] = collections.Counter()
    for path in files(root):
        if path.suffix not in {".rs", ".c", ".h", ".cpp", ".js", ".mjs", ".ts", ".py"}:
            continue
        relative = path.relative_to(root).as_posix()
        text = path.read_text()
        if path.suffix == ".rs":
            counts[relative] += rust_count(text, relative, faults)
        if path.suffix != ".py":
            counts[relative] += len(MARKER.findall(text))
            continue
        comments = [
            token.string
            for token in tokenize.generate_tokens(io.StringIO(text).readline)
            if token.type == tokenize.COMMENT
        ]
        counts[relative] += sum(len(MARKER.findall(comment)) for comment in comments)
        if any(re.search("#" + r"\s*noqa\b", comment, re.IGNORECASE) for comment in comments):
            faults.append(f"{relative}: noqa suppression is forbidden")
    return counts


def check_ruff(root: Path) -> list[str]:
    """Compare Ruff findings with the recorded file and code pairs."""
    faults = []
    baseline = "tools/lint/ruff-baseline.toml"
    ruff = tomllib.loads((root / baseline).read_text())
    if (
        set(ruff) != {"extend", "lint"}
        or ruff["extend"] != "ruff.toml"
        or set(ruff["lint"]) != {"extend-per-file-ignores"}
    ):
        faults.append(f"{baseline}: unexpected baseline keys")
    ignored = ruff.get("lint", {}).get("extend-per-file-ignores", {})
    expected_pairs = {(path, code) for path, codes in ignored.items() for code in codes}
    if shutil.which("ruff") is None:
        faults.append("MISSING TOOL: ruff")
        return faults
    # env resolves Ruff through PATH; every argument is fixed, including the source directories.
    result = subprocess.run(
        [
            "/usr/bin/env",
            "ruff",
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "--output-format",
            "json",
            "--",
            "tools",
            "tests",
        ],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in {0, 1}:
        faults.append("tools/lint/ruff.toml: ruff execution failed: " + result.stderr.strip())
        return faults
    actual_pairs = {
        (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
        for item in json.loads(result.stdout)
    }
    if actual_pairs != expected_pairs:
        faults.append(f"{baseline}: ruff (file, code) pairs differ")
    return faults


def baseline_text(root: Path) -> str:
    """Return the joined baseline: the file, or the join of tools/lint/baseline.d/."""
    path = root / "tools/lint/baseline.txt"
    if path.is_file():
        return path.read_text()
    spec = importlib.util.spec_from_file_location("parts", root / "tools/parts.py")
    if spec is None or spec.loader is None:
        msg = "tools/parts.py cannot be loaded"
        raise OSError(msg)
    parts = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(parts)
    return parts.joined(parts.here(), parts.text_of)["tools/lint/baseline.txt"]


def check(root: Path) -> tuple[list[str], int]:
    """Return faults and the number of counted baseline exceptions."""
    faults = check_config(root)
    counts = scan(root, faults)
    baseline = {}
    for line in baseline_text(root).splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        path, count = line.split()
        if path in baseline or int(count) <= 0:
            faults.append("tools/lint/baseline.txt: duplicate or nonpositive entry")
        baseline[path] = int(count)
    for path in sorted(set(counts) | set(baseline)):
        if counts[path] != baseline.get(path, 0):
            faults.append(
                f"{path}: exception count {counts[path]} != baseline {baseline.get(path, 0)}"
            )
    faults.extend(check_ruff(root))
    return [f"check_lints: {fault}" for fault in faults], sum(baseline.values())


def self_test(root: Path) -> list[str]:
    """Given a passing copy, reject each required lint policy regression."""
    mutations = [
        ("src/lib.rs", UNSAFE_POLICY, "#![deny(unsafe_code)]"),
        ("src/lib.rs", UNSAFE_POLICY, "#![forbid(unsafe_code)]"),
        ("src/lib.rs", SIMD_GATE + "\n", ""),
        ("src/lib.rs", 'not(feature = "simd"), forbid', 'feature = "simd", forbid'),
        ("src/lib.rs", "", "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
        ("src/batch.rs", "", '\n#[expect(unsafe_code, reason = "probe")]\nmod probe {}\n'),
        ("Cargo.toml", 'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'),
        ("src/lib.rs", "", '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'),
        ("src/lib.rs", "", "\n#[cfg_attr(test, allow(dead_code))]\nfn probe() {}\n"),
        ("src/lib.rs", "", "\n#[expect(dead_code)]\nfn probe() {}\n"),
        ("capi/tests/smoke.c", "", "\n// NOLINTNEXTLINE\n"),
        ("tools/check_specs.py", "", "\n# " + "noqa\n"),
        ("tools/lint/baseline.txt", "", "src/lib.rs 999\n"),
        (
            "tools/lint/ruff-baseline.toml",
            'extend = "ruff.toml"',
            'unexpected = true\nextend = "ruff.toml"',
        ),
    ]
    with tempfile.TemporaryDirectory(prefix="lint-standard-") as directory:
        copy = Path(directory) / "repo"
        shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP), symlinks=True)
        joined = copy / "tools/lint/baseline.txt"
        if not joined.is_file():
            joined.write_text(baseline_text(copy))
        faults, _ = check(copy)
        if faults:
            return ["check_lints: self-test: pristine copy failed", *faults]
        for path, before, after in mutations:
            target = copy / path
            original = target.read_text()
            changed = original.replace(before, after, 1) if before else original + after
            target.write_text(changed)
            if path == "src/batch.rs" and not check_config(copy):
                return ["check_lints: self-test: second unsafe exception passed R1"]
            if not check(copy)[0]:
                return [f"check_lints: self-test: mutation in {path} was accepted"]
            target.write_text(original)
    return []


def main() -> int:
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
