"""Generate independent fresh O/S points, never calling the crate under test."""

from __future__ import annotations

import argparse
import csv
import datetime as dt
import importlib.util
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable
    from types import ModuleType

    from numpy.random import Generator

ROOT = Path(__file__).resolve().parents[2]
MONEY = {
    "fv": 2, "pv": 2, "pmt": 2, "ipmt": 3, "ppmt": 3, "annuity_pv": 2,
    "annuity_fv": 2, "growing_annuity_pv": 3, "sinking_fund_payment": 2,
    "schedule": 2, "balance_after": 2, "total_interest": 2, "total_paid": 2, "rate": 1 ,
    "compound_amount": 0, "continuous_amount": 0,
}

# Fresh points perturb only these base cases (the largest fixture case number per function
# when the evidence was made). Rows that a later oracle change appends get higher case
# numbers and are not bases, so the same seed gives the same fresh points.
BASE_CASE_LIMIT = {
    "absorption_probabilities": 6, "add": 6, "annuity_fv": 39, "annuity_pv": 39,
    "balance_after": 48, "compound_amount": 99, "continuous_amount": 22, "declining_balance": 25,
    "determinant": 10, "distribution_after": 9, "double_declining_balance": 25,
    "effective_rate": 40, "expected_steps": 6, "fundamental_matrix": 6, "fv": 726,
    "growing_annuity_pv": 20, "growing_perpetuity": 6, "inverse": 9, "ipmt": 68, "irr": 17,
    "is_row_stochastic": 8, "mirr": 11, "multiply": 7, "nominal_rate": 37, "nper": 75, "npv": 34,
    "perpetuity": 11, "pmt": 721, "power": 9, "ppmt": 68, "pv": 726, "rate": 22, "schedule": 43,
    "simple_interest": 26, "sinking_fund_payment": 32, "solve": 10, "stationary_distribution": 7,
    "straight_line": 6, "sum_of_years_digits": 13, "time_to_multiple": 23, "total_interest": 7,
    "total_paid": 7,
}


def module(path: Path) -> ModuleType:
    """Load a permitted reference by path."""
    spec = importlib.util.spec_from_file_location("reference", path)
    if spec is None or spec.loader is None:
        message = f"cannot load reference module: {path}"
        raise ImportError(message)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


def encode(values: Iterable) -> str:
    """Write binary64 reference values with seventeen significant digits."""
    return ",".join(format(float(v), ".17g") for v in values)


def candidate(oracle: ModuleType, base: dict[str, str], kind: str, rng: Generator) -> list:
    """Perturb an amount or matrix entry, retaining integer periods and dimensions."""
    name = base["function"]
    integer = oracle.FUNCS[name][3]
    args = [float(v) for v in base["args"].split(",")]
    choices = [i for i, v in enumerate(args)
               if i not in integer and i >= MONEY.get(name, 0) and v != 0]
    if name in {"compound_amount", "continuous_amount"}:
        choices = [0]
    if not choices:
        return []
    index = rng.choice(choices)
    args[index] *= rng.uniform(0.97, 1.03)
    if name in {"stationary_distribution", "distribution_after"}:
        n = int(args[0])
        if n < 2:
            return []
        offset = 1 if name == "stationary_distribution" else 2
        for row in range(n):
            weights = rng.integers(1, 1024 // n, size=n - 1).tolist()
            weights.append(1024 - sum(weights))
            args[offset + row*n:offset + (row+1)*n] = [v/1024 for v in weights]
    args = oracle.round_args(args, set(integer), kind)
    return [int(v) if i in integer else oracle.M(v) for i, v in enumerate(args)]


def evaluate(oracle: ModuleType, upstream: ModuleType | None, probe: tuple[str, list, str],
             kind: str) -> list[str] | None:
    """Require independent O/S agreement and retain numpy matrix comparisons."""
    name, args, timing = probe
    fo, fs, skind, integer, kmin, scale, _ = oracle.FUNCS[name]
    when = int(timing == "begin")
    try:
        values = oracle.as_list(fo(args, when))
        oracle.check_route_s((name, args, when), fs, skind, values, timing)
        scales = oracle.row_scale((name, args, when), fo, scale, set(integer), values)
    except (oracle.FixtureError, ValueError, ZeroDivisionError):
        return None
    if not all(oracle.mpmath.isfinite(v) and
               abs(v) < oracle.MAXV[kind] / oracle.NEAR_OVERFLOW for v in values + scales):
        return None
    reference = None
    if (name in oracle.VEC and name != "schedule") or name == "determinant":
        reference = oracle.np_matrix(name, args, kind)
    if upstream and hasattr(upstream, name):
        if name in {"fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt"}:
            reference = [getattr(upstream, name)(*[float(v) for v in args], when=when)]
        elif name in {"npv", "irr", "mirr"}:
            call = {"npv": lambda: upstream.npv(float(args[0]), list(map(float, args[1:]))),
                    "irr": lambda: upstream.irr(list(map(float, args))),
                    "mirr": lambda: upstream.mirr(list(map(float, args[2:])),
                                                 float(args[0]), float(args[1]))}
            reference = [call[name]()]
    return [timing, encode(args), encode(values), encode(scales), str(kmin),
            encode(reference) if reference is not None else "-"]


def generate(oracle: ModuleType, upstream: ModuleType | None, kind: str,
             plan: tuple[int, int] = (6, 20261206)) -> list[list[str]]:
    """Draw `plan[0]` fresh points per function with seed `plan[1]`, rejecting duplicates."""
    points, seed = plan
    suffix = "_f32" if kind == "f32" else ""
    with (ROOT / f"tests/fixtures/finite{suffix}.tsv").open() as source:
        fixtures = list(csv.DictReader((s for s in source if not s.startswith("#")),
                                      delimiter="\t"))
    seen = {(r["function"], r["when"], tuple(map(float, r["args"].split(","))))
            for r in fixtures}
    rows = []
    rng = oracle.numpy.random.default_rng(seed)
    for name in oracle.FUNCS:
        bases = [r for r in fixtures if r["function"] == name and not r["o"].startswith("err:")
                 and int(r["case"]) <= BASE_CASE_LIMIT[name]]
        count = 0
        for attempt in range(300 * points):
            base = bases[(attempt * 7) % len(bases)]
            args = candidate(oracle, base, kind, rng)
            key = (name, base["when"], tuple(map(float, args)))
            if not args or key in seen:
                continue
            result = evaluate(oracle, upstream, (name, args, base["when"]), kind)
            if result is None:
                continue
            rows.append([kind, name, str(count), *result])
            seen.add(key)
            count += 1
            if count == points:
                break
        if count != points:
            message = f"only {count} fresh points for {name} {kind}"
            raise RuntimeError(message)
    return rows


UPSTREAM_ROUTE = {"fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt", "npv", "irr", "mirr"}


def check_values(oracle: ModuleType, row: list[str], old: dict[str, str], *,
                 upstream: bool = True) -> bool:
    """Compare independently recomputed values at the recorded tolerance.

    Without an upstream module the upstream X of the TVM and cash-flow rows cannot be
    recomputed; that X is then not checked here (tests/sverif.rs compares it with the crate)
    and the function returns False.
    """
    kind, name, case, _, _, values, _, kmin, reference = row
    if not upstream and name in UPSTREAM_ROUTE and reference == "-" and old["x"] != "-":
        check_values(oracle, row, {**old, "x": "-"})
        return False
    for new, key in ((values, "o"), (reference, "x")):
        if "-" in (new, old[key]):
            if new != old[key]:
                message = "fresh evidence reference availability changed"
                raise RuntimeError(message)
            continue
        scales = old["scale"].split(",")
        if len(scales) == 1:
            scales *= len(new.split(","))
        for actual, expected, scale in zip(new.split(","), old[key].split(","),
                                           scales, strict=True):
            error = abs(float(actual) - float(expected))
            bound = int(kmin) * float(oracle.EPS[kind]) * float(scale)
            if not error <= bound:
                message = f"{kind} {name} case {case} {key}: {error} > {bound}"
                raise RuntimeError(message)
    return True


def check_recorded(oracle: ModuleType, rows: list[list[str]], *, upstream: bool = True) -> None:
    """Check stored evidence without changing the generated file."""
    with (ROOT / "tests/sverif/generated/fresh_points.tsv").open() as source:
        recorded = list(csv.DictReader((s for s in source if not s.startswith("#")),
                                       delimiter="\t"))
    if len(rows) != len(recorded):
        message = "fresh evidence row count changed"
        raise RuntimeError(message)
    for row, old in zip(rows, recorded, strict=True):
        identity = row[:5] + row[6:8]
        keys = ("type", "function", "case", "when", "args", "scale", "k")
        if identity != [old[key] for key in keys]:
            changed = [key for key, new in zip(keys, identity, strict=True)
                       if new != old[key]]
            message = ("fresh evidence inputs, scales or tolerance changed: "
                       f"{old['type']} {old['function']} case {old['case']} "
                       f"fields {','.join(changed)}")
            raise RuntimeError(message)
    skipped = sum(not check_values(oracle, row, old, upstream=upstream)
                  for row, old in zip(rows, recorded, strict=True))
    print(f"fresh evidence: {len(rows)} O/S rows checked; X within recorded tolerances; "
          f"{skipped} upstream X values not recomputed (no upstream module)")


def main() -> None:
    """Write dated independent evidence for both precisions."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    parser.add_argument("--check", action="store_true",
                        help="recompute O/S evidence and check the recorded rows without writing")
    parser.add_argument("--python-parity", action="store_true",
                        help="write 20 points per function and type for the Python parity tests")
    options = parser.parse_args()
    oracle = module(ROOT / "tools/oracle/gen_fixtures.py")
    if options.python_parity:
        write_python_parity(oracle)
        return
    upstream = module(options.upstream_src) if options.upstream_src else None
    with oracle.mpmath.workdps(oracle.DPS):
        rows = generate(oracle, upstream, "f64") + generate(oracle, upstream, "f32")
        for kind in ("f64", "f32"):
            tiny = float(oracle.numpy.nextafter(oracle.NP[kind](0), oracle.NP[kind](1)))
            for name in ("pmt", "sinking_fund_payment"):
                args = [oracle.M(tiny), oracle.M(0.25), oracle.M(1)]
                if name == "pmt":
                    args.append(oracle.M(0))
                fo, _, _, integer, kmin, scale, _ = oracle.FUNCS[name]
                values = oracle.as_list(fo(args, 0))
                factor = oracle.mpmath.quad(
                    lambda t, r=args[0]: oracle.mpmath.exp(t * oracle.mpmath.log1p(r)),
                    [0, args[1]])
                factor *= oracle.mpmath.log1p(args[0]) / args[0]
                check = (-oracle.mpmath.exp(args[1] * oracle.mpmath.log1p(args[0]))
                         if name == "pmt" else 1) / factor
                assert abs(values[0] - check) <= oracle.AGREE
                scales = oracle.row_scale((name, args, 0), fo, scale, set(integer), values)
                rows.append([kind, name, "underflow", "end", encode(args), encode(values),
                             encode(scales), str(kmin), "-"])
    if options.check:
        check_recorded(oracle, rows, upstream=upstream is not None)
        return
    today = dt.datetime.now(dt.UTC).date()
    version = getattr(upstream, "__version__", "source") if upstream else "none"
    header = (f"# generator: tools/sverif/fresh_points.py {today} "
              f"mpmath {oracle.mpmath.__version__} upstream {version} "
              f"numpy {oracle.numpy.__version__} python {sys.version.split()[0]} "
              f"precision {oracle.DPS} version 1.0\n")
    width = max(len(row[4].split(",")) for row in rows)
    columns = "type\tfunction\tcase\twhen\targs\to\tscale\tk\tx\t"
    columns += "\t".join(f"arg{i}" for i in range(width)) + "\n"
    rows = [row + row[4].split(",") + ["-"] * (width - len(row[4].split(","))) for row in rows]
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(
        header + columns + "\n".join("\t".join(row) for row in rows) + "\n")


PYTHON_PARITY = ROOT / "tests/sverif/generated/python_fresh_points.tsv"


def write_python_parity(oracle: ModuleType) -> None:
    """Write 20 fresh O/S points per function and type for the binding parity tests."""
    plan = (20, 20261207)
    with oracle.mpmath.workdps(oracle.DPS):
        rows = generate(oracle, None, "f64", plan) + generate(oracle, None, "f32", plan)
    today = dt.datetime.now(dt.UTC).date()
    header = (f"# generator: tools/sverif/fresh_points.py --python-parity {today} "
              f"mpmath {oracle.mpmath.__version__} numpy {oracle.numpy.__version__} "
              f"python {sys.version.split()[0]} precision {oracle.DPS} seed {plan[1]}\n")
    columns = "type\tfunction\tcase\twhen\targs\to\tscale\tk\tx\n"
    PYTHON_PARITY.write_text(header + columns + "\n".join("\t".join(r) for r in rows) + "\n")


if __name__ == "__main__":
    main()
