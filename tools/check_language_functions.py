"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt lists the functions that language has not written yet.
Each list only becomes shorter: --write updates only changed languages and removes empty files.
When the folder does not exist, --write creates it from the current gaps.
--exports compares the header with the names in the compiled C library.
"""

import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
GAP_HEADER = (
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    short = name.removeprefix("finite_")  # a language can leave out the word of the library
    return {plain(n) + rest for n in {name, short} for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Read one sorted function list per language; reject the old shared file."""
    legacy = path.with_suffix(".txt")
    if legacy.exists():
        message = (
            "tools/language_gaps.txt is obsolete: take the version of the base; "
            "when the base has no file, run `git rm tools/language_gaps.txt`, then "
            "`python3 -I tools/check_language_functions.py --write`"
        )
        raise ValueError(message)
    gaps: set[tuple[str, str]] = set()
    for file in sorted(path.iterdir()) if path.exists() else []:
        if file.stem not in LANGUAGES or file.name != file.stem + ".txt" or not file.is_file():
            message = f"{file}: unknown language gap file"
            raise ValueError(message)
        text = file.read_text(encoding="utf-8")
        lines = text.splitlines()[1:]
        if (
            not text.startswith(GAP_HEADER)
            or not lines
            or lines != sorted(set(lines))
            or any(not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", name) for name in lines)
        ):
            message = (
                f"{file}: expected the gap header and a nonempty sorted list of function names"
            )
            raise ValueError(message)
        gaps |= {(file.stem, name) for name in lines}
    return gaps


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Update only changed language lists; an existing folder only loses gaps."""
    before = read_gaps(path)
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    if path.exists():
        now &= before
    path.mkdir(parents=True, exist_ok=True)
    for language in sorted({x for x, _ in before | now}):
        previous = {n for x, n in before if x == language}
        current = {n for x, n in now if x == language}
        if previous == current:
            continue
        file = path / (language + ".txt")
        if current:
            file.write_text(
                GAP_HEADER + "".join(n + "\n" for n in sorted(current)), encoding="utf-8"
            )
        else:
            file.unlink()


def test_gap_storage() -> None:
    """Given shared gaps, when one language changes, then only its file changes."""
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "tools/language_gaps"
        initial = {("go", "finite_fv"), ("java", "finite_fv"), ("go", "finite_pv")}
        write_gaps(path, initial, [])
        assert read_gaps(path) == initial
        assert {p.name for p in path.iterdir()} == {"go.txt", "java.txt"}
        other = path / "java.txt"
        before, modified = other.read_bytes(), other.stat().st_mtime_ns
        remaining = initial - {("go", "finite_fv")}
        assert "go: finite_fv is there: run --write" in check(remaining, [], read_gaps(path))
        write_gaps(path, remaining, [])
        assert read_gaps(path) == remaining
        assert other.read_bytes() == before
        assert other.stat().st_mtime_ns == modified
        # Given an existing list, new missing functions and languages cannot be added.
        write_gaps(path, remaining | {("go", "finite_npv"), ("perl", "finite_fv")}, [])
        assert read_gaps(path) == remaining
        assert not (path / "perl.txt").exists()
        assert "go: finite_npv is absent" in check(
            remaining | {("go", "finite_npv")}, [], read_gaps(path)
        )
        write_gaps(path, {("java", "finite_fv")}, [])
        assert not (path / "go.txt").exists()
        assert other.read_bytes() == before
        # A deleted language file stays absent, even if the sources regress.
        write_gaps(path, initial, [])
        assert read_gaps(path) == {("java", "finite_fv")}
        write_gaps(path, set(), [])
        assert not list(path.iterdir())
        # A documented exception also removes its gap, but an invalid reason still fails.
        path.rmdir()
        write_gaps(path, initial, [("go", "*", "Provided by another API")])
        assert read_gaps(path) == {("java", "finite_fv")}
        assert any(
            "this is no reason" in error
            for error in check(initial, [("go", "*", "later")], read_gaps(path))
        )


def test_gap_validation() -> None:
    """Given invalid gap paths, when checked or written, then they are rejected."""
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "tools/language_gaps"
        path.mkdir(parents=True)
        wrong = path / "unknown.txt"
        wrong.write_text("finite_fv\n", encoding="utf-8")
        for operation in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
            message = ""
            try:
                operation()
            except ValueError as error:
                message = str(error)
            assert "unknown.txt" in message
        wrong.unlink()
        legacy = path.with_suffix(".txt")
        legacy.write_text("finite_fv: go\n", encoding="utf-8")
        for operation in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
            message = ""
            try:
                operation()
            except ValueError as error:
                message = str(error)
            assert "git rm tools/language_gaps.txt" in message
            assert "python3 -I tools/check_language_functions.py --write" in message


def gap_git(root: Path, *arguments: str) -> str:
    """Run Git only in the disposable merge test repository."""
    result = subprocess.run(
        ["/bin/sh"],
        input=shlex.join(
            [
                "git",
                "-c",
                "user.name=Gap tests",
                "-c",
                "user.email=gaps@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
                *arguments,
            ]
        ),
        cwd=root,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    return result.stdout.strip()


def test_gap_merge() -> None:
    """Given two languages, when each removes the same function, then Git merges both."""
    if shutil.which("git") is None:
        print("language gap merge self-test: SKIPPED (git is absent)")
        return
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        path = root / "tools/language_gaps"
        initial = {(x, n) for x in ("go", "java") for n in ("finite_fv", "finite_pv")}
        write_gaps(path, initial, [])
        gap_git(root, "init", "--quiet")
        gap_git(root, "add", "tools")
        gap_git(root, "commit", "--quiet", "-m", "Initial gaps")
        base = gap_git(root, "rev-parse", "HEAD")
        write_gaps(path, initial - {("go", "finite_fv")}, [])
        gap_git(root, "add", "tools")
        gap_git(root, "commit", "--quiet", "-m", "Complete Go function")
        first = gap_git(root, "rev-parse", "HEAD")
        gap_git(root, "checkout", "--quiet", "--detach", base)
        write_gaps(path, initial - {("java", "finite_fv")}, [])
        gap_git(root, "add", "tools")
        gap_git(root, "commit", "--quiet", "-m", "Complete Java function")
        gap_git(root, "merge", "--quiet", "--no-edit", first)
        assert read_gaps(path) == {(x, "finite_pv") for x in ("go", "java")}
        assert not gap_git(root, "ls-files", "--unmerged")


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Check gap storage and merging, then detect a removed function in each language."""
    test_gap_storage()
    test_gap_validation()
    test_gap_merge()
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    done = subprocess.run(
        ["/bin/sh", "-c", 'exec nm --dynamic --defined-only --format=posix "$LIBRARY"'],
        env={**os.environ, "LIBRARY": library},
        capture_output=True,
        text=True,
        check=True,
    )
    there = {x.split()[0] for x in done.stdout.splitlines() if x.startswith("rm_")}
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    try:
        main()
    except ValueError as error:
        sys.exit(str(error))
