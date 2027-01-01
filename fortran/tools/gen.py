"""Write the Fortran module, the replay test and the README function list from the C header.

Usage: gen.py [--check]. Sources: capi/include/ricemath_finite_math.h and docs/pages/functions.md.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_finite_math.h"
UNCERTAIN = ROOT / "capi/include/ricemath_finite_math_uncertain.h"
MATRIX = ("a", "b", "p", "q", "r")
SQUARE_P = [("size(p,2) /= size(p,1)", "p")]
SQUARE_Q = [("size(q,2) /= size(q,1)", "q")]
SQUARE_A = [("size(a,2) /= size(a,1)", "a")]
# name: (inputs, C sizes, wrong-shape checks, output shape, work size, order of a reference row).
ARRAYS = {
    "npv": ("rate values", {"count": "size(values)"}, [], "", "", "rate values*"),
    "irr": ("values", {"count": "size(values)"}, [], "", "", "values*"),
    "mirr": ("values finance_rate reinvest_rate", {"count": "size(values)"}, [], "", "",
             ("finance_rate reinvest_rate values*")),
    "add": ("a b", {"rows": "size(a,1)", "cols": "size(a,2)"},
            [("any(shape(b) /= shape(a))", "b")], "rows cols", "",
            "rows cols a(rows,cols) b(rows,cols)"),
    "multiply": ("a b", {"m": "size(a,1)", "k": "size(a,2)", "p": "size(b,2)"},
                 [("size(b,1) /= size(a,2)", "b")], "m p", "", "m k p a(m,k) b(k,p)"),
    "power": ("a e", {"n": "size(a,1)"}, SQUARE_A, "n n", "2*n*n", "n e a(n,n)"),
    "determinant": ("a", {"n": "size(a,1)"}, SQUARE_A, "", "n*n", "n a(n,n)"),
    "solve": ("a b", {"n": "size(a,1)"}, [*SQUARE_A, ("size(b) /= size(a,1)", "b")], "n", "n*n",
              "n a(n,n) b(n)"),
    "inverse": ("a", {"n": "size(a,1)"}, SQUARE_A, "n n", "n*n", "n a(n,n)"),
    "is_row_stochastic": ("p tol", {"n": "size(p,1)"}, SQUARE_P, "", "", "n tol p(n,n)"),
    "distribution_after": ("p start steps", {"n": "size(p,1)"},
                           [*SQUARE_P, ("size(start) /= size(p,1)", "start")], "n", "n",
                           "n steps p(n,n) start(n)"),
    "stationary_distribution": ("p", {"n": "size(p,1)"}, SQUARE_P, "n", "2*n*n+n", "n p(n,n)"),
    "fundamental_matrix": ("q", {"t": "size(q,1)"}, SQUARE_Q, "t t", "2*t*t", "t q(t,t)"),
    "expected_steps": ("q", {"t": "size(q,1)"}, SQUARE_Q, "t", "2*t*t+t", "t q(t,t)"),
    "absorption_probabilities": ("q r", {"t": "size(q,1)", "a": "size(r,2)"},
                                 [*SQUARE_Q, ("size(r,1) /= size(q,1)", "r")], "t a", "3*t*t",
                                 "t a q(t,t) r(t,a)"),
}


DATED = ("npv_dated", "irr_dated", "xnpv", "xnpv_with", "xirr", "xirr_all", "xnpv_u", "xirr_u")


def dated_functions() -> list[tuple[str, list[tuple[str, str]]]]:
    """Return (name, [(ctype, argument)]) for the dated cash flow functions (f64 forms)."""
    pat = r"^int32_t rm_finite_(\w+)\((.*)\);$"
    out = []
    for m in re.finditer(pat, HEADER.read_text(), re.MULTILINE):
        if m.group(1) in DATED:
            args = [a.strip().rsplit(" ", 1) for a in m.group(2).split(",")]
            out.append((m.group(1), [(t + " *" if a[0] == "*" else t, a.lstrip("*"))
                                     for t, a in args]))
    return out


RESULT_NAMES = {"out": "res", "out_value": "value", "out_std_dev": "std_dev"}


def dated_formals(args: list[tuple[str, str]]) -> list[str]:
    """Return the Fortran dummy names of one dated function, without `err`."""
    skip = {"count", "detail", "out_len", "found"}
    return [RESULT_NAMES.get(a, a) for _, a in args if a not in skip]


def dated_interface(name: str, args: list[tuple[str, str]], suf: str, kind: str) -> str:
    """Return the C interface of one dated function."""
    decls = []
    for ctype, a in args:
        word = ctype.replace("const ", "").replace(" *", "")
        if a == "detail":
            decls.append(f"type(rm_detail), intent(out) :: {a}")
            continue
        base = {"size_t": "integer(c_size_t)", "int64_t": "integer(c_int64_t)"}.get(
            word, f"real({kind})")
        if ctype.startswith("const "):
            decls.append(f"{base}, intent(in) :: {a}(*)")
        elif "*" not in ctype:
            decls.append(f"{base}, value :: {a}")
        elif a == "out" and name == "xirr_all":
            decls.append(f"{base}, intent(inout) :: {a}(*)")
        else:
            decls.append(f"{base}, intent(inout) :: {a}")
    names = ", ".join(a for _, a in args)
    head = (f'      function c_{name}{suf}({names}) bind(c, name="rm_finite_{name}{suf}") '
            "result(code)")
    lines = [head, "         import"] + [f"         {d}" for d in decls]
    lines += ["         integer(c_int32_t) :: code", f"      end function c_{name}{suf}"]
    return "\n".join(map(wrap, lines))


def dated_decls(name: str, args: list[tuple[str, str]], kind: str) -> list[str]:
    """Return the Fortran declarations of the dummy arguments."""
    decl = []
    for t, a in args:
        f = RESULT_NAMES.get(a, a)
        if a in ("count", "detail", "out_len", "found"):
            continue
        if t.startswith("const "):
            base = "integer(c_int64_t)" if "int64" in t else f"real({kind})"
            decl.append(f"{base}, intent(in) :: {f}(:)")
        elif a == "out" and name == "xirr_all":
            decl.append(f"real({kind}), intent(inout) :: res(:)")
        elif a.startswith("out"):
            decl.append(f"real({kind}), intent(out) :: {f}")
        else:
            decl.append(f"real({kind}), intent(in) :: {f}")
    return decl


def dated_checks(args: list[tuple[str, str]], arrays: list[str]) -> list[str]:
    """Return the length checks of the array arguments."""
    position = [a for _, a in args]
    body = []
    for f in arrays[1:]:
        orig = next(a for a in position if RESULT_NAMES.get(a, a) == f)
        body += [f"if (size({f}) /= size({arrays[0]})) then",
                 (f"   call local_error(err, RM_LENGTH_MISMATCH, {position.index(orig) - 1}, "
                  f"'{f}', &"),
                 "      'must have as many values as the amounts')", "   return", "end if"]
    return body


def dated_call_args(args: list[tuple[str, str]], first: str) -> list[str]:
    """Return the actual arguments of the C call."""
    special = {"count": f"int(size({first}), c_size_t)",
               "out_len": "int(size(res), c_size_t)", "found": "found_c"}
    return [special.get(a, RESULT_NAMES.get(a, a)) for _, a in args]


def dated_procedure(name: str, args: list[tuple[str, str]], suf: str, kind: str) -> str:
    """Return the Fortran subroutine of one dated function and one precision."""
    formals = dated_formals(args)
    arrays = [RESULT_NAMES.get(a, a) for t, a in args if t.startswith("const ")]
    decl = dated_decls(name, args, kind)
    all_roots = name == "xirr_all"
    if all_roots:
        decl.append("integer, intent(out) :: found")
        formals.append("found")
    decl += ["type(rm_error), intent(out) :: err", "type(rm_detail) :: detail",
             "integer(c_int32_t) :: code"]
    outs = [RESULT_NAMES.get(a, a) for t, a in args if a.startswith("out") and a != "out_len"]
    body = ["found = 0", "found_c = 0"] if all_roots else [f"{o} = 0" for o in outs]
    if all_roots:
        decl.append("integer(c_size_t) :: found_c")
    body += dated_checks(args, arrays)
    call = dated_call_args(args, arrays[0])
    body += [f"code = c_{name}{suf}({', '.join(call)})", "call read_error(code, detail, err)"]
    if all_roots:
        body.append("found = int(found_c)")
    specific = f"{name}_f32" if suf else f"{name}_f64"
    lines = [f"   subroutine {specific}({', '.join([*formals, 'err'])})"]
    lines += [f"      {x}" for x in decl + body] + [f"   end subroutine {specific}"]
    return "\n".join(map(wrap, lines))

# Header functions that are written by hand in fortran/tools/bonds_*.f90
# (the generator handles one result).
NOT_OFFERED = {
    "bond_price", "bond_yield", "bond_duration", "zero_coupon_price", "zero_coupon_yield",
    "day_count_factor", "days_between", "is_leap_year",
    "loan_summary", "loan_compare", "extra_payment_effect", "savings_goal",
}  # fmt: skip

def functions() -> list[tuple[str, list[tuple[str, str]]]]:
    """Return (name, [(ctype, argument)]) for each f64 computing function.

    The linear programming functions are written by hand.
    """
    out = []
    pat = r"^int32_t rm_finite_(\w+)\((.*)\);$"
    plain_names = set(re.findall(pat, HEADER.read_text(), re.MULTILINE))
    plain_names = {name for name, _ in plain_names}
    for m in re.finditer(pat, HEADER.read_text(), re.MULTILINE):
        fname = m.group(1)
        # The forms of this language come with its own task (also used by COBOL).
        if fname.endswith(("_ratio", "_i64")) and fname.rsplit("_", 1)[0] in plain_names:
            continue
        if (fname.endswith("_f32") or fname == "error_kind" or fname.startswith("lp_")
                or fname in NOT_OFFERED or fname in DATED):
            continue
        args = [a.strip().rsplit(" ", 1) for a in m.group(2).split(",")]
        out.append((m.group(1), [(t + " *" if a[0] == "*" else t, a.lstrip("*")) for t, a in args]))
    return out


def measured_names() -> set[str]:
    """Return the names that have a C _propagate function."""
    return set(re.findall(r"rm_finite_(\w+)_propagate\(", UNCERTAIN.read_text()))


def measured_interface(name: str, args: list[tuple[str, str]], suf: str, kind: str) -> str:
    """Return the C interface of the _propagate function of one function."""
    ints = [a for t, a in args if t in ("uint32_t", "size_t") and a != "when"]
    ints += [a for _, a in args if a == "when"]
    cname = f"c_{name}_propagate{suf}"
    names = ["value", "std_dev", "corr", *ints, "out_value", "out_std_dev", "out_note",
             "out_grad", "detail"]
    head = (f'      function {cname}({", ".join(names)}) '
            f'bind(c, name="rm_finite_{name}_propagate{suf}") result(code)')
    lines = [head, "         import",
             f"         real({kind}), intent(in) :: value(*), std_dev(*)",
             "         type(c_ptr), value :: corr"]
    lines += [f"         integer(c_int32_t), value :: {a}" for a in ints]
    lines += [f"         real({kind}), intent(out) :: out_value, out_std_dev",
              "         integer(c_int32_t), intent(out) :: out_note",
              f"         real({kind}), intent(inout) :: out_grad(*)",
              "         type(rm_detail), intent(out) :: detail",
              "         integer(c_int32_t) :: code", f"      end function {cname}"]
    return "\n".join(map(wrap, lines))


def measured_procedure(name: str, args: list[tuple[str, str]], suf: str, kind: str,
                       specific: str) -> str:
    """Return the Fortran subroutine of one measured function and one precision."""
    reals = [a for t, a in args if t in ("double", "float")]
    ints = [a for t, a in args if t in ("uint32_t", "size_t")]
    has_when = any(a == "when" for _, a in args)
    n = len(reals)
    mtype = "rm_measured" + suf
    rtype = "rm_measured_result" + suf
    formals = [*inputs(name, args), "res", "err", *(["when"] if has_when else []), "corr"]
    decl = [f"type({mtype}), intent(in) :: {', '.join(reals)}"]
    decl += [f"integer, intent(in) :: {a}" for a in ints]
    decl += [f"type({rtype}), intent(out) :: res", "type(rm_error), intent(out) :: err"]
    if has_when:
        decl.append("integer, intent(in), optional :: when")
    decl += [f"real({kind}), intent(in), optional :: corr(:,:)",
             "type(rm_detail) :: detail", "integer(c_int32_t) :: code, note",
             f"real({kind}) :: value({n}), dev({n}), grad({n}), out_v, out_s",
             f"real({kind}), target :: flat({n * n})", "type(c_ptr) :: cptr"]
    if has_when:
        decl.append("integer(c_int32_t) :: timing")
    quoted = ", ".join(f"'{a}'" for a in reals)
    decl.append(f"character(len=16), parameter :: names({n}) = [character(len=16) :: {quoted}]")
    body = []
    if has_when:
        body += ["timing = RM_END", "if (present(when)) timing = int(when, c_int32_t)"]
    for a in ints:
        body += [f"if ({a} < 0) then",
                 *refuse("RM_INVALID_INPUT", 0, a, "must be 0 or more"), "end if"]
    body += [f"value = [{', '.join(a + '%value' for a in reals)}]",
             f"dev = [{', '.join(a + '%std_dev' for a in reals)}]",
             f"call corr_pointer(corr, {n}, flat, cptr, err)", "if (err%failed()) return"]
    call = ["value", "dev", "cptr"] + [f"int({a}, c_int32_t)" for a in ints]
    call += ["timing"] if has_when else []
    call += ["out_v", "out_s", "note", "grad", "detail"]
    body += [f"code = c_{name}_propagate{suf}({', '.join(call)})",
             "call finish(code, detail, note, names, out_v, out_s, grad, err, res)"]
    lines = [f"   subroutine {specific}({', '.join(formals)})"]
    lines += [f"      {x}" for x in decl + body] + [f"   end subroutine {specific}"]
    return "\n".join(map(wrap, lines))


def inputs(name: str, args: list[tuple[str, str]]) -> list[str]:
    """Return the Fortran input names of one function, without `when`."""
    if name in ARRAYS:
        return ARRAYS[name][0].split()
    if name == "schedule":
        return ["rate", "nper", "principal"]
    return [a for _, a in args if a not in ("out", "detail", "when")]


def wrap(line: str) -> str:
    """Break a long Fortran line."""
    indent = len(line) - len(line.lstrip())
    out = []
    while len(line) > 100:
        cut = line.rfind(", ", 0, 98) + 1
        if cut <= indent + 4:
            cut = line.rfind(" ", indent + 5, 98)
        out.append(line[:cut].rstrip() + " &")
        line = " " * (indent + 4) + line[cut:].lstrip()
    return "\n".join([*out, line])


def interface(name: str, args: list[tuple[str, str]], suf: str, kind: str) -> str:
    """Return the C interface of one function."""
    decls = []
    for ctype, a in args:
        arg = "k_" if name == "multiply" and a == "k" else a
        word = ctype.replace("const ", "").replace(" *", "")
        if a == "detail":
            decls.append(f"type(rm_detail), intent(out) :: {arg}")
            continue
        if "period" in word:
            decls.append(f"type(rm_period{suf}), intent(inout) :: {arg}(*)")
            continue
        base = {"size_t": "integer(c_size_t)", "uint32_t": "integer(c_int32_t)",
                "int32_t": "integer(c_int32_t)"}.get(word, f"real({kind})")
        if ctype.startswith("const "):
            decls.append(f"{base}, intent(in) :: {arg}(*)")
        elif "*" not in ctype:
            decls.append(f"{base}, value :: {arg}")
        elif a == "out" and (name not in ARRAYS or not ARRAYS[name][3]):
            decls.append(f"{base}, intent(inout) :: {arg}")
        else:
            decls.append(f"{base}, intent(inout) :: {arg}(*)")
    names = ", ".join("k_" if name == "multiply" and a == "k" else a for _, a in args)
    head = (f'      function c_{name}{suf}({names}) bind(c, name="rm_finite_{name}{suf}") '
            "result(code)")
    lines = [head, "         import"]
    lines += [f"         {d}" for d in decls]
    lines += ["         integer(c_int32_t) :: code", f"      end function c_{name}{suf}"]
    return "\n".join(map(wrap, lines))


def refuse(kind: str, position: int, arg: str, reason: str) -> list[str]:
    """Return the Fortran lines that report an error before the C call."""
    return [f"   call local_error(err, {kind}, {position}, '{arg}', &",
            f"      '{reason}')", "   return"]


def _decls(
    name: str, args: list[tuple[str, str]], suf: str, kind: str, names: list[str],
) -> list[str]:
    """Return the declarations of the input dummies, the result and its helpers."""
    ctypes = {a: t for t, a in args}
    outshape = ARRAYS.get(name, ("", {}, [], "", "", ""))[3]
    decl = []
    for a in names:
        t = ctypes.get(a, "")
        if name in ARRAYS and "*" in t:
            colons = ":,:" if a in MATRIX and not (a == "b" and name == "solve") else ":"
            decl.append(f"real({kind}), intent(in) :: {a}({colons})")
        elif t in ("uint32_t", "size_t"):
            decl.append(f"integer, intent(in) :: {a}")
        else:
            decl.append(f"real({kind}), intent(in) :: {a}")
    if name == "schedule":
        return [*decl, f"type(rm_period{suf}), allocatable, intent(out) :: res(:)"]
    if name == "is_row_stochastic":
        return [*decl, "logical, intent(out) :: res", "integer(c_int32_t) :: flag"]
    if outshape:
        colons = ",".join(":" * len(outshape.split()))
        return [*decl, f"real({kind}), allocatable, intent(out) :: res({colons})",
                f"real({kind}), allocatable :: flat(:)"]
    return [*decl, f"real({kind}), intent(out) :: res"]


def _alloc_body(
    name: str, args: list[tuple[str, str]], names: list[str], dims: list[str], outshape: str,
) -> list[str]:
    """Return the checks before the C call, then the allocations of the buffers."""
    _, sizes, checks, _, work, _ = ARRAYS.get(name, ("", {}, [], "", "", ""))
    ctypes = {a: t for t, a in args}
    position = [a for _, a in args]
    sized = [a for a in names if ctypes.get(a) in ("uint32_t", "size_t")]
    refused = [(c, a, "RM_LENGTH_MISMATCH", "the shape does not fit the other inputs")
               for c, a in checks]
    refused += [(f"{a} < 0", a, "RM_INVALID_INPUT", "must be 0 or more") for a in sized]
    body = []
    for cond, a, kind, why in refused:
        body += [f"if ({cond}) then", *refuse(kind, position.index(a), a, why), "end if"]
    alloc = []
    if name == "schedule":
        alloc.append("res(nper)")
    elif outshape:
        alloc.append(f"flat({'*'.join(dims)})")
    if work:
        expr = work
        for key, value in sizes.items():
            expr = re.sub(rf"\b{key}\b", value, expr)
        alloc.append(f"work({expr})")
    for item in alloc:
        body += [f"allocate({item}, stat=stat)", "if (stat /= 0) then"]
        body += refuse("RM_UNKNOWN_ERROR", -1, "", "not enough memory")
        body.append("end if")
    if work:
        body.append("work = 0")
    if outshape:
        body.append("flat = 0")
    return body


def _call_args(
    name: str, args: list[tuple[str, str]], sizes: dict[str, str], names: list[str],
    outshape: str,
) -> list[str]:
    """Return the actual arguments of the C call."""
    call = []
    for ctype, a in args:
        if a in sizes:
            call.append(f"int({sizes[a]}, c_size_t)")
        elif a == "when":
            call.append("timing")
        elif a in ("out", "x") and "*" in ctype:
            call.append("flag" if name == "is_row_stochastic" else "flat" if outshape else "res")
        elif name in ARRAYS and "*" in ctype and a in names:
            matrix = a in MATRIX and not (a == "b" and name == "solve")
            call.append(f"by_rows({a})" if matrix else a)
        elif ctype in ("uint32_t", "size_t"):
            call.append(f"int({a}, c_int32_t)")
        else:
            call.append(a)
    return call


def procedure(
    name: str, args: list[tuple[str, str]], suf: str, kind: str, specific: str
) -> str:
    """Return the Fortran subroutine of one function and one precision."""
    names = inputs(name, args)
    formals = names + ["res", "err"] + (["when"] if ("when" in [a for _, a in args]) else [])
    _, sizes, _, outshape, work, _ = ARRAYS.get(name, ("", {}, [], "", "", ""))
    dims = ["nper"] if name == "schedule" else [sizes[d] for d in outshape.split()]
    decl = _decls(name, args, suf, kind, names)
    body = []
    decl.append("type(rm_error), intent(out) :: err")
    if ("when" in [a for _, a in args]):
        decl += ["integer, intent(in), optional :: when", "integer(c_int32_t) :: timing"]
        body += ["timing = RM_END", "if (present(when)) timing = int(when, c_int32_t)"]
    decl += ["type(rm_detail) :: detail", "integer(c_int32_t) :: code"]
    if work:
        decl.append(f"real({kind}), allocatable :: work(:)")
    if dims or work:
        decl.append("integer :: stat")
    if name == "is_row_stochastic":
        body += ["res = .false.", "flag = 0"]
    elif not dims:
        body.append("res = 0")
    body += _alloc_body(name, args, names, dims, outshape)
    call = _call_args(name, args, sizes, names, outshape)
    body.extend((f"code = c_{name}{suf}({', '.join(call)})", "call read_error(code, detail, err)"))
    if name == "schedule":
        body.append("if (code /= 0) deallocate(res)")
    if name == "is_row_stochastic":
        body.append("res = flag == 1")
    if outshape:
        flat = f"transpose(reshape(flat, [{dims[1]}, {dims[0]}]))" if len(dims) == 2 else "flat"
        body.append(f"if (code == 0) res = {flat}")
    lines = [f"   subroutine {specific}({', '.join(formals)})"]
    lines += [f"      {x}" for x in decl + body] + [f"   end subroutine {specific}"]
    return "\n".join(map(wrap, lines))


def module() -> str:
    """Return src/ricemath_finite_math.f90."""
    head = (ROOT / "fortran/tools/head.f90").read_text()
    publics, generics, faces, procs = [], [], [], []
    measured = measured_names()
    for name, args in functions():
        publics.append(f"   public :: {name}")
        more = "".join(f"\n      module procedure {name}_m{b}" for b in ("64", "32")
                       if name in measured)
        generics.append(f"   interface {name}\n"
                        f"      module procedure {name}_f64, {name}_f32{more}\n"
                        f"   end interface {name}")
        for suf, kind, specific in (("", "c_double", f"{name}_f64"),
                                    ("_f32", "c_float", f"{name}_f32")):
            faces.append(interface(name, args, suf, kind))
            procs.append(procedure(name, args, suf, kind, specific))
            if name in measured:
                short = "m64" if not suf else "m32"
                faces.append(measured_interface(name, args, suf, kind))
                procs.append(measured_procedure(name, args, suf, kind, f"{name}_{short}"))
    for name, args in dated_functions():
        publics.append(f"   public :: {name}")
        generics.append(f"   interface {name}\n      module procedure {name}_f64, {name}_f32\n"
                        f"   end interface {name}")
        for suf, kind in (("", "c_double"), ("_f32", "c_float")):
            faces.append(dated_interface(name, args, suf, kind))
            procs.append(dated_procedure(name, args, suf, kind))
    text = (
        head.replace("!@PUBLIC", "\n".join(publics)).replace("!@GENERICS", "\n".join(generics))
        .replace("!@INTERFACES", "\n".join(faces)).replace("!@PROCEDURES", "\n\n".join(procs))
    )
    # The linear programming code is written by hand: types and interfaces, then procedures.
    decl = (ROOT / "fortran/tools/lp_decl.f90").read_text()
    proc = (ROOT / "fortran/tools/lp_proc.f90").read_text()
    decl += (ROOT / "fortran/tools/bonds_decl.f90").read_text()
    proc += (ROOT / "fortran/tools/bonds_proc.f90").read_text()
    end_interface = "   end interface corr_pointer\n\n"
    return text.replace(end_interface, end_interface + decl, 1).replace(
        "\nend module ricemath_finite_math", f"{proc}\nend module ricemath_finite_math", 1
    )


def replay_case(name: str, args: list[tuple[str, str]], *, single: bool) -> str:
    """Return the replay code of one function and one precision."""
    ctypes = {a: t for t, a in args}
    kind = "real32" if single else "real64"
    names = inputs(name, args)
    layout = ARRAYS[name][5].split() if name in ARRAYS else names
    decl, body, at = ["integer :: at"], [], 1
    for item in layout:
        base = item.split("(")[0].rstrip("*")
        if item.endswith("*"):
            decl.append(f"real({kind}), allocatable :: {base}(:)")
            body.append(f"{base} = real(v({at}:), {kind})")
        elif "(" in item:
            dims = item[item.index("(") + 1:-1].split(",")
            decl.append(f"real({kind}), allocatable :: {base}({','.join(':' * len(dims))})")
            total = "*".join(f"d_{d}" for d in dims)
            chunk = f"real(v(at:min(at+{total}-1, size(v))), {kind})"
            if len(dims) == 2:
                chunk = f"real(table(v, at, d_{dims[0]}, d_{dims[1]}), {kind})"
            body += [f"{base} = {chunk}", f"at = at + {total}"]
        else:
            if base not in names:
                decl.append(f"integer :: d_{base}")
                body.append(f"d_{base} = nint(v({at}))")
            elif ctypes.get(base) in ("uint32_t", "size_t"):
                decl.append(f"integer :: {base}")
                body.append(f"{base} = nint(v({at}))")
            else:
                decl.append(f"real({kind}) :: {base}")
                body.append(f"{base} = real(v({at}), {kind})")
            at += 1
    body.insert(sum(1 for x in layout if "(" not in x), f"at = {at}")
    outshape = ARRAYS[name][3] if name in ARRAYS else ""
    suf = "_f32" if single else ""
    if name == "schedule":
        decl += [f"type(rm_period{suf}), allocatable :: res(:)", "integer :: number"]
        take = ["number = nint(v(4))",
                "if (.not. err%failed()) y = real([res(number)%payment, res(number)%interest, &",
                "   res(number)%principal, res(number)%balance], real64)"]
    elif name == "is_row_stochastic":
        decl.append("logical :: res")
        take = ["y = [merge(1.0_real64, 0.0_real64, res)]"]
    elif outshape:
        rank = len(outshape.split())
        decl.append(f"real({kind}), allocatable :: res({','.join(':' * rank)})")
        value = "transpose(res)" if rank == 2 else "res"
        take = [f"if (.not. err%failed()) y = real(reshape({value}, [size(res)]), real64)"]
    else:
        decl.append(f"real({kind}) :: res")
        take = ["y = [real(res, real64)]"]
    call = names + ["res", "err"] + (["timing"] if ("when" in [a for _, a in args]) else [])
    body.append(f"call {name}({', '.join(call)})")
    lines = ["block"] + [f"   {x}" for x in decl + body + take] + ["end block"]
    return "\n".join(wrap("         " + x) for x in lines)


def replay() -> str:
    """Return test/cases.inc."""
    out = ["! Made by fortran/tools/gen.py. Do not edit.", "select case (name)"]
    for name, args in functions():
        out += [f"case ('{name}')", "   if (single) then", replay_case(name, args, single=True),
                "   else", replay_case(name, args, single=False), "   end if"]
    out += ["case default", "   known = .false.", "end select"]
    return "\n".join(out) + "\n"


def sections() -> dict[str, str]:
    """Map each function name to its section of functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    pat = r"^### (\w+)\n(.*?)(?=^#{2,3} |\Z)"
    return {m.group(1): m.group(2) for m in re.finditer(pat, text, re.MULTILINE | re.DOTALL)}


def readme_section(name: str, args: list[tuple[str, str]], text: str) -> str:
    """Return the README section of one function."""
    names = inputs(name, args)
    shown = set(names) | ({"when"} if ("when" in [a for _, a in args]) else set())
    plain = re.search(r"^\*\*In plain words:\*\*.*$", text, re.MULTILINE).group(0)
    bullets = re.search(r"\*\*Inputs:\*\*\n\n(.*?)\n\n", text, re.DOTALL).group(1).split("\n")
    keep = []
    for line in bullets:
        found = re.findall(r"`(\w+)`", line.split(":")[0])
        if found and not set(found) & shown:
            continue
        shown_line = line.replace("`When::End` or `When::Begin`",
                                  "`RM_END` (the default) or `RM_BEGIN`")
        keep.append(
            re.sub(r"`(rows|m|k|n|t|a|p) \* (cols|k|p|n|t|a)`", r"`\1` by `\2`", shown_line))
    if name == "add":
        keep = ["- `a`, `b`: matrices of the same size; finite numbers."]
    if name == "multiply":
        keep = ["- `a`, `b`: matrices of finite numbers; `b` has as many rows as `a` has columns."]
    result = re.search(r"^\*\*Result:\*\*.*$", text, re.MULTILINE).group(0)
    result = re.sub(r" (is|are) written to `(out|x)`", r" \1 given in `res`", result)
    if name == "is_row_stochastic":
        result = "**Result:** `res` is `.true.` when the matrix is valid, `.false.` when it is not."
    if name == "schedule":
        result = ("**Result:** `res` has one `rm_period` for each payment, with `number`, "
                  "`payment`, `interest`, `principal` and `balance`.")
    call = names + ["res", "err"] + (["when"] if ("when" in [a for _, a in args]) else [])
    return (f"### {name}\n\n`call {name}({', '.join(call)})`\n\n{plain}\n\n**Inputs:**\n\n"
            + "\n".join(keep) + f"\n\n{result}\n")


def outputs() -> dict[Path, str]:
    """Return every made file as {path: text}."""
    base = ROOT / "fortran"
    out = {base / "src/ricemath_finite_math.f90": module(), base / "test/cases.inc": replay()}
    readme = base / "README.md"
    if readme.exists():
        docs = sections()
        block = "\n".join(readme_section(n, a, docs[n]) for n, a in functions())
        out[readme] = re.sub(
            r"(<!-- functions -->\n).*?(<!-- end functions -->)",
            lambda m: m.group(1) + "\n" + block + "\n" + m.group(2),
            readme.read_text(), flags=re.DOTALL)
    return out


def main() -> None:
    """Write the files, or with --check fail when one differs."""
    check = "--check" in sys.argv
    bad = []
    for path, text in outputs().items():
        if check:
            if not path.exists() or path.read_text() != text:
                bad.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    if bad:
        sys.exit("gen.py: out of date: " + ", ".join(bad))


if __name__ == "__main__":
    main()
