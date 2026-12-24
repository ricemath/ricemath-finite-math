"""Add one 'With uncertainty' line to each function section of docs/pages/functions.md.

Usage: add_uncertainty_lines.py (run from the repository root). The line comes from the table in
docs/uncertainty-scope.md. A section that has the line is not changed.
"""

import re
from pathlib import Path


def scope_rows(text: str) -> dict[str, list[str]]:
    """Return the plain-function rows of the scope table, by function name."""
    rows = {}
    for line in text.splitlines():
        cells = [x.strip() for x in line.strip().strip("|").split("|")]
        if len(cells) != 4 or "::" not in cells[0]:
            continue
        mod, name = cells[0].strip("`").split("::")
        if mod == "Float" or name.endswith(("_u", "_propagate")) or mod.endswith("_u"):
            continue
        rows[name] = cells
    return rows


def uncertainty_line(name: str, row: list[str] | None) -> str:
    """Build the line for one function."""
    if row is None:
        return "**With uncertainty:** This function takes plain numbers only.\n\n"
    if row[1] != "in scope":
        why = row[1].replace("out of scope: ", "")
        return f"**With uncertainty:** This function takes plain numbers only ({why}).\n\n"
    seams = row[3]
    if seams == "none inside the domain":
        seams = "none inside the domain, so no output is unavailable"
    return (
        f"**With uncertainty:** Call `{name}_u` in Rust, or the same name in the other languages, "
        "with one measured number (value, std_dev) for each real input, "
        "in the order of the plain call. "
        "Warning `near_limit`: the nominal value plus or minus 2 std_dev leaves the range "
        f"({row[2]}). Corners and jumps: {seams}. At a corner you get the result with a "
        "`near_limit` warning and the larger +/-. "
        "At a jump the output is unavailable, with the reason.\n\n"
    )


def main() -> None:
    """Edit docs/pages/functions.md."""
    rows = scope_rows(Path("docs/uncertainty-scope.md").read_text())
    path = Path("docs/pages/functions.md")
    parts = re.split(r"(?m)^(### \w+\n)", path.read_text())
    out = [parts[0]]
    for i in range(1, len(parts), 2):
        head, body = parts[i], parts[i + 1]
        name = head[4:].strip()
        if "**With uncertainty:**" not in body:
            line = uncertainty_line(name, rows.get(name))
            if "**Method:**" in body:
                j = body.index("**Method:**")
                body = body[:j] + line + body[j:]
            else:
                body = body.rstrip("\n") + "\n\n" + line
        out += [head, body]
    path.write_text("".join(out))


if __name__ == "__main__":
    main()
