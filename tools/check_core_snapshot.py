"""Check the vendored num-core copy against its SNAPSHOT (standard library only).

Usage: python3 -I tools/check_core_snapshot.py [folder]     (default: vendor/generated/num-core)
       python3 -I tools/check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file of the folder. A missing,
extra, changed or linked file fails the check and the file is named.
"""

import hashlib
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_snapshot(snap: pathlib.Path) -> dict[str, str]:
    """Return the path to sha256 map of the SNAPSHOT file."""
    want = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            want[parts[2]] = parts[1]
    return want


def check_listed(folder: pathlib.Path, want: dict[str, str]) -> list[str]:
    """Check each listed file: present, regular, unchanged."""
    errors = []
    for rel, digest in sorted(want.items()):
        path = folder / rel
        if path.is_symlink():
            errors.append(f"{rel}: is a link")
        elif not path.is_file():
            errors.append(f"{rel}: is missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            errors.append(f"{rel}: changed")
    return errors


def check_extra(folder: pathlib.Path, want: dict[str, str]) -> list[str]:
    """Refuse files in the folder that SNAPSHOT does not list."""
    errors = []
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_dir() and not path.is_symlink():
            continue
        if rel != "SNAPSHOT" and rel not in want:
            errors.append(f"{rel}: is not in SNAPSHOT")
    return errors


def check(folder: pathlib.Path) -> list[str]:
    """Return the faults of one folder."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    want = read_snapshot(snap)
    return check_listed(folder, want) + check_extra(folder, want)


def self_test() -> int:
    """Run the checks on altered copies below target/."""
    work = ROOT / "target" / "check_core_snapshot_selftest"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    try:
        good = work / "copy"
        shutil.copytree(DEFAULT, good)
        if check(good):
            print("self-test: a clean copy fails", file=sys.stderr)
            return 1
        cases = {
            "changed": lambda d: (d / "NOTICE").write_bytes(b"x" + (d / "NOTICE").read_bytes()),
            "is missing": lambda d: (d / "NOTICE").unlink(),
            "is not in SNAPSHOT": lambda d: (d / "extra.txt").write_text("x"),
            "is a link": lambda d: (
                (d / "NOTICE").unlink(),
                (d / "NOTICE").symlink_to(d / "README.md"),
            ),
        }
        for name, break_it in cases.items():
            bad = work / name.replace(" ", "_")
            shutil.copytree(good, bad)
            break_it(bad)
            errors = check(bad)
            if not any(name in e and e.startswith(("NOTICE", "extra.txt")) for e in errors):
                print(f"self-test: case '{name}' not found: {errors}", file=sys.stderr)
                return 1
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print("check_core_snapshot self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Entry point."""
    if argv == ["--self-test"]:
        return self_test()
    folder = pathlib.Path(argv[0]) if argv else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    if not errors:
        print("check_core_snapshot: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
