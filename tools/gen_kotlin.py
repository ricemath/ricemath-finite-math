"""Write the Kotlin wrapper files from the Java sources (Usage: gen_kotlin.py [--check])."""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass, field
from itertools import starmap
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from c_number_forms import REASON, names

ROOT = Path(__file__).resolve().parent.parent
JAVA_DIR = ROOT / "java/src/main/java/com/ricemath/finitemath"
KOTLIN_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/finitemath/kotlin"
README = ROOT / "kotlin/README.md"
OMITTED = ROOT / "kotlin/not-in-this-package.tsv"
HEADERS = (
    ROOT / "capi/include/ricemath_finite_math.h",
    ROOT / "capi/include/ricemath_finite_math_uncertain.h",
)
JAVA_PAGE = ROOT / "java/README.md"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- BEGIN GENERATED FUNCTIONS -->"
END = "<!-- END GENERATED FUNCTIONS -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
DEFAULT_REASON = "The Java package has no method for this function."
JAVA_PACKAGE = "com.ricemath.finitemath"
PRIMITIVES = {
    "double": "Double",
    "float": "Float",
    "long": "Long",
    "int": "Int",
    "boolean": "Boolean",
    "String": "String",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "int[]": "IntArray",
    "long[]": "LongArray",
}
TOP_TYPES = ("When", "Measured", "UncertainResult", "Period", "PeriodF32")
KEYWORDS = frozenset(
    {
        "as",
        "break",
        "class",
        "continue",
        "do",
        "else",
        "false",
        "for",
        "fun",
        "if",
        "in",
        "interface",
        "is",
        "null",
        "object",
        "package",
        "return",
        "super",
        "this",
        "throw",
        "true",
        "try",
        "typealias",
        "typeof",
        "val",
        "var",
        "when",
        "while",
    }
)
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*?)\*/\s*^    public static ([^=;{(]+?)\(([^)]*)\)\s*\{",
    re.DOTALL | re.MULTILINE,
)
HEADER_FUNCTION = re.compile(r"^[\w ]+\*?\s?\*?(rm_finite_\w+)\(", re.MULTILINE)


@dataclass
class Method:
    """One public static Java method with its documentation."""

    owner: str
    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: list[str]
    tags: dict[str, str]
    cnames: list[str] = field(default_factory=list)


def snake(name: str) -> str:
    """Return a camelCase name in snake_case."""
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def split_doc(raw: str) -> tuple[list[str], dict[str, str]]:
    """Split a Javadoc comment into the description lines and the tag texts."""
    lines = [re.sub(r"^\s*\* ?", "", x).rstrip() for x in raw.strip().split("\n")]
    doc: list[str] = []
    tags: dict[str, str] = {}
    current = None
    for line in lines:
        tag = re.match(r"@(param \w+|return|throws \w+)\s*(.*)", line)
        if tag:
            current = tag.group(1)
            tags[current] = tag.group(2)
        elif current:
            tags[current] += " " + line.strip()
        else:
            doc.append(line)
    return doc, tags


def c_names(body: str) -> list[str]:
    """Return the C function names that a Java method body calls."""
    found = re.findall(r'"(rm_finite_\w+)"', body)
    found += [f"rm_finite_{c}_propagate" for c in re.findall(r'run\(\s*"[^"]+",\s*"(\w+)"', body)]
    found += [f"rm_finite_{snake(c)}_propagate" for c in re.findall(r"\b(\w+)Propagate\(", body)]
    found += ["rm_finite_version" for _ in re.findall(r"Native\.version\(\)", body)]
    found += [f"rm_finite_lp_{snake(c)}" for c in re.findall(r'"(lp_\w+)"', body)]
    return list(dict.fromkeys(found))


def parse_java(owner: str) -> list[Method]:
    """Return the public static methods of one Java class."""
    text = (JAVA_DIR / f"{owner}.java").read_text()
    methods = []
    for m in METHOD.finditer(text):
        head = m.group(2).split()
        end = text.find("\n    }\n", m.end())
        params = []
        for part in re.split(r",\s*(?![^<]*>)", m.group(3).strip()):
            if part.strip():
                kind, _, pname = part.strip().rpartition(" ")
                params.append((kind.strip(), pname))
        doc, tags = split_doc(m.group(1))
        method = Method(owner, head[-1], " ".join(head[:-1]), params, doc, tags)
        method.cnames = c_names(text[m.end() : end])
        methods.append(method)
    return methods


def kotlin_type(java: str, nested: set[str]) -> str:
    """Return the Kotlin type of a Java type."""
    if java in PRIMITIVES:
        return PRIMITIVES[java]
    if java.endswith("[]"):
        return f"Array<{kotlin_type(java[:-2], nested)}>"
    if java.startswith("Predicate<"):
        return f"({kotlin_type(java[10:-1], nested)}) -> Boolean"
    if java == "List<UncertaintyWarning>":
        return "List<UncertaintyWarning>"
    nested.add(java)
    return java.rsplit(".", maxsplit=1)[-1]


def kotlin_name(name: str) -> str:
    """Return a Kotlin name, in backticks when it is a keyword."""
    return f"`{name}`" if name in KEYWORDS else name


def clean(text: str) -> str:
    """Return Javadoc text as KDoc text."""
    text = re.sub(r"</?p>", "", text)
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(
        r"\{@link ([^}(]*)[^}]*\}", lambda m: "[" + m.group(1).replace("#", "") + "]", text
    )
    return re.sub(r"\s+", " ", text).strip()


def param_list(method: Method, nested: set[str]) -> tuple[str, str]:
    """Return the Kotlin parameter list and the call arguments of a method."""
    decl, args = [], []
    for kind, pname in method.params:
        ktype = kotlin_type(kind, nested)
        doc = method.tags.get(f"param {pname}", "")
        default = ""
        if re.search(r"\bnull\b", doc):
            ktype += "?"
            default = " = null"
        elif kind == "When":
            default = " = When.END"
        decl.append(f"{kotlin_name(pname)}: {ktype}{default}")
        args.append(kotlin_name(pname))
    return ", ".join(decl), ", ".join(args)


def kdoc(method: Method) -> str:
    """Return the KDoc comment of a method."""
    lines = [clean(x) for x in method.doc if clean(x)]
    out = ["    /**"] + [f"     * {x}" for x in lines]
    out.append("     *")
    for tag, text in method.tags.items():
        label = "@" + tag if not tag.startswith("throws") else "@throws " + tag.split()[1]
        out.append(f"     * {label} {clean(text)}")
    names = ", ".join(f"`{c}`" for c in method.cnames) or "none"
    out.extend((f"     * @see C function: {names}", "     */"))
    return "\n".join(out)


def kotlin_function(method: Method, nested: set[str], alias: str) -> str:
    """Return the Kotlin source of one wrapper function."""
    decl, args = param_list(method, nested)
    ret = kotlin_type(method.ret, nested)
    call = f"{alias}.{method.name}({args})"
    return f"{kdoc(method)}\n    fun {method.name}({decl}): {ret} = {call}\n"


def kotlin_file(owner: str, methods: list[Method]) -> str:
    """Return the source of one wrapper object."""
    nested: set[str] = set()
    alias = f"{JAVA_PACKAGE}.{owner}"
    body = "\n".join(kotlin_function(m, nested, alias) for m in methods)
    imports = {"java.time.LocalDate"} if "LocalDate" in nested else set()
    for name in nested:
        if name in TOP_TYPES or name.startswith(("Bonds.", "WholeTask.")):
            imports.add(f"{JAVA_PACKAGE}.{name}")
        elif name[0].isupper() and name not in {"LocalDate", "String"}:
            imports.add(f"{JAVA_PACKAGE}.LinearProgramming.{name}")
    if owner == "FiniteMath":
        imports.add(f"{JAVA_PACKAGE}.When")
    lines = "\n".join(f"import {i}" for i in sorted(imports))
    head = f"{BANNER}\npackage {JAVA_PACKAGE}.kotlin\n\n{lines}\n\n"
    doc = f"/** {owner}: named and default arguments over the Java class `{owner}`. */\n"
    return f"{head}{doc}object {owner} {{\n{body}}}\n"


def header_functions() -> list[str]:
    """Return the C function names of the headers."""
    names: list[str] = []
    for path in HEADERS:
        names += HEADER_FUNCTION.findall(path.read_text())
    return names


def java_reasons() -> dict[str, str]:
    """Return the reasons that the Java page gives for functions with no method."""
    pattern = re.compile(r"^- `(rm_finite_\w+)`: (\S.*)$", re.MULTILINE)
    return {k: v.replace("\t", " ") for k, v in pattern.findall(JAVA_PAGE.read_text())}


def default_reason(name: str) -> str:
    """Return the reason for a function that no Java method calls."""
    if name in names(ROOT):
        return REASON
    if name == "rm_finite_math_note_text":
        return "The note text is part of the result of a call with Measured inputs."
    if name.endswith("_propagate_f32"):
        return "The Java package has the Measured form for Double only, not for Float."
    if name.endswith("_u"):
        return "The Java package calls the propagate function of the same name, not this call."
    return DEFAULT_REASON


def omitted_text(covered: set[str]) -> str:
    """Return the text of kotlin/not-in-this-package.tsv."""
    reasons = java_reasons()
    rows = [
        f"{name}\t{reasons.get(name, default_reason(name))}"
        for name in header_functions()
        if name not in covered
    ]
    return "\n".join(rows) + "\n"


def plain_words() -> dict[str, str]:
    """Return the In plain words paragraph of each function in functions.md."""
    text = FUNCTIONS_PAGE.read_text()
    out: dict[str, str] = {}
    pattern = r"^###\s+`?([A-Za-z0-9_]+)`?[^\n]*\n(.*?)(?=^#{1,3}\s|\Z)"
    for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        para = re.search(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
        if para:
            out[norm(m.group(1))] = para.group(1).strip()
    return out


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return clean(text).replace("|", "/")


def table_row(name: str, group: list[Method]) -> str:
    """Return the table line of one function name."""
    first = next((m for m in group if m.params and m.params[0][0] == "double"), group[0])
    first = next((m for m in group if "double" in [p[0] for p in m.params]), first)
    inputs = "; ".join(
        f"`{p[1]}` ({cell(first.tags.get('param ' + p[1], ''))})" for p in first.params
    )
    result = cell(first.tags.get("return", ""))
    forms = ", ".join(sorted({form(m) for m in group}))
    return f"| `{name}` | {inputs or 'none'} | {result} | {forms} |"


def form(method: Method) -> str:
    """Return the name of the number form of a method."""
    kinds = {p[0] for p in method.params}
    if "Measured" in kinds:
        return "Measured"
    if kinds & {"float", "float[]"} or method.ret.startswith("float"):
        return "Float"
    return "Double"


def signature(method: Method) -> str:
    """Return the Kotlin signature text of a method."""
    nested: set[str] = set()
    decl, _ = param_list(method, nested)
    return f"{method.owner}.{method.name}({decl}): {kotlin_type(method.ret, nested)}"


def details(name: str, group: list[Method], words: dict[str, str]) -> str:
    """Return the page section of one function, or an empty text."""
    para = words.get(norm(name))
    if not para or group[0].owner != "FiniteMath":
        return ""
    first = next((m for m in group if form(m) == "Double"), group[0])
    return (
        f"### {name}\n\n**In plain words:** {para}\n\n"
        f"**Kotlin:** `{signature(first)}`. The `Float` and `Measured` forms, when they exist, "
        "have the same name.\n\n"
    )


def page_block(methods: list[Method]) -> str:
    """Return the generated block of the page."""
    groups: dict[str, list[Method]] = {}
    for m in methods:
        groups.setdefault(m.name, []).append(m)
    words = plain_words()
    rows = list(starmap(table_row, groups.items()))
    table = "| Function | Inputs, with units | Result, with unit | Forms |\n|---|---|---|---|\n"
    sections = "".join(details(n, g, words) for n, g in groups.items())
    return f"{BEGIN}\n\n## Function table\n\n{table}" + "\n".join(rows) + f"\n\n{sections}{END}"


def render() -> dict[Path, str]:
    """Return the text of each generated file."""
    all_methods: list[Method] = []
    files: dict[Path, str] = {}
    for owner in ("FiniteMath", "LinearProgramming"):
        methods = parse_java(owner)
        all_methods += methods
        files[KOTLIN_DIR / f"{owner}.kt"] = kotlin_file(owner, methods)
    covered = {c for m in all_methods for c in m.cnames}
    files[OMITTED] = omitted_text(covered)
    text = README.read_text()
    block = page_block(all_methods)
    pattern = re.compile(re.escape(BEGIN) + ".*?" + re.escape(END), re.DOTALL)
    if not pattern.search(text):
        message = f"{README}: the markers {BEGIN} and {END} are missing"
        raise SystemExit(message)
    files[README] = pattern.sub(lambda _: block, text)
    return files


def main() -> int:
    """Write the files, or with --check compare them."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    bad = 0
    for path, text in render().items():
        current = path.read_text() if path.exists() else None
        if args.check and current != text:
            print(f"gen_kotlin: {path.relative_to(ROOT)} is not up to date")
            bad = 1
        elif not args.check and current != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main())
