"""Check that each wheel in FOLDER holds the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

Each *.whl in FOLDER must have LICENSE-MIT, LICENSE-APACHE and NOTICE in its
*.dist-info/licenses/ folder, and each copy must equal the root file after the
line ends are made the same (Windows can change them). Exits 1 and names the
problem when a file is missing or differs, or when FOLDER has no wheel.
"""

import pathlib
import sys
import zipfile

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def same_lines(data: bytes) -> bytes:
    """Return data with Windows line ends (CRLF) made into LF."""
    return data.replace(b"\r\n", b"\n")


def wheel_problems(wheel: pathlib.Path, roots: dict[str, bytes]) -> list[str]:
    """Return the licence problems of one wheel, as text lines."""
    found: dict[str, bytes] = {}
    with zipfile.ZipFile(wheel) as archive:
        for name in archive.namelist():
            parts = name.split("/")
            if len(parts) == 3 and parts[0].endswith(".dist-info") and parts[1] == "licenses":
                found[parts[2]] = archive.read(name)
    problems = []
    for licence in LICENCES:
        if licence not in found:
            problems.append(f"{wheel.name}: no {licence} in *.dist-info/licenses/")
        elif same_lines(found[licence]) != same_lines(roots[licence]):
            problems.append(f"{wheel.name}: {licence} differs from the repository root file")
    return problems


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]; return the exit status."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = pathlib.Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no .whl file in {folder}", file=sys.stderr)
        return 1
    roots: dict[str, bytes] = {}
    for licence in LICENCES:
        path = ROOT / licence
        if not path.is_file():
            msg = f"check_wheel_licences: missing {licence} in the repository root"
            print(msg, file=sys.stderr)
            return 1
        roots[licence] = path.read_bytes()
    problems: list[str] = []
    for wheel in wheels:
        problems.extend(wheel_problems(wheel, roots))
    for problem in problems:
        print(f"check_wheel_licences: {problem}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) carry {', '.join(LICENCES)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
