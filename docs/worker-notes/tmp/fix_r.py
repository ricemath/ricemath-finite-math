p = "r/tools/gen.py"
s = open(p).read()


def rep(a, b):
    global s
    assert a in s, a
    s = s.replace(a, b, 1)


LIST = "list[tuple[str, str]]"
rep("def functions():", f"def functions() -> list[tuple[str, {LIST}]]:")
rep(
    '''def c_wrapper(name, args, single):
    """Return the C wrapper of one function and its number of SEXP arguments."""''',
    '''def out_argument(arg: str, ctype: str, n: str, flt: str, suffix: str) -> tuple[str, str]:
    """Return the C declaration of an output argument and the C expression of the result."""
    if "period" in ctype:
        return (
            f"rm_finite_period{suffix} *out = zeros({n}, sizeof *out);",
            f"periods{suffix}(out, (R_xlen_t)({n}))",
        )
    if "int32_t" in ctype:
        return (
            f"int32_t *{arg} = zeros(1, sizeof *{arg});",
            f"Rf_ScalarInteger(*{arg})",
        )
    return (
        f"{flt} *{arg} = zeros({n}, sizeof *{arg});",
        f"numbers{suffix}({arg}, (R_xlen_t)({n}))",
    )


def c_wrapper(name: str, args: LIST, single: bool) -> tuple[str, list[str]]:
    """Return the C wrapper of one function and its number of SEXP arguments."""'''.replace(
        "LIST", LIST
    ),
)
rep(
    '''            n = lengths.get(arg, "1")
            if "period" in ctype:
                body.append(f"rm_finite_period{suffix} *out = zeros({n}, sizeof *out);")
                result = f"periods{suffix}(out, (R_xlen_t)({n}))"
            elif "int32_t" in ctype:
                body.append(f"int32_t *{arg} = zeros(1, sizeof *{arg});")
                result = f"Rf_ScalarInteger(*{arg})"
            else:
                body.append(f"{flt} *{arg} = zeros({n}, sizeof *{arg});")
                result = f"numbers{suffix}({arg}, (R_xlen_t)({n}))"
            call.append(arg)''',
    '''            declaration, result = out_argument(arg, ctype, lengths.get(arg, "1"), flt, suffix)
            body.append(declaration)
            call.append(arg)''',
)
rep("def c_file():", "def c_file() -> str:")
rep("def signature(name, args):", f"def signature(name: str, args: {LIST}) -> list[str]:")
rep("def r_function(name, args):", f"def r_function(name: str, args: {LIST}) -> str:")
rep("def sections():", "def sections() -> dict[str, str]:")
rep(
    "def readme_section(name, args, text):",
    f"def readme_section(name: str, args: {LIST}, text: str) -> str:",
)
rep(
    '''    for line in bullets:
        found = re.findall(r"`(\\w+)`", line.split(":")[0])''',
    '''    for bullet in bullets:
        found = re.findall(r"`(\\w+)`", bullet.split(":")[0])''',
)
rep(
    '''        line = line.replace("`When::End`''',
    '''        line = bullet.replace("`When::End`''',
)
rep(
    "def rd(name, usage, params, title):",
    "def rd(name: str, usage: str, params: list[str], title: str) -> str:",
)
rep("def outputs():", "def outputs() -> dict[Path, str]:")
rep('names + ["single"]', '[*names, "single"]')
rep("def main():", "def main() -> None:")
open(p, "w").write(s)
