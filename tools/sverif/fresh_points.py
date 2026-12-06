"""Generate fresh independent O/S points; never import the library under test."""

import argparse
import csv
import datetime
import importlib.util
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def module(path):
    """Load the permitted oracle or upstream source by path."""
    spec = importlib.util.spec_from_file_location("reference", path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


def main():
    """Draw six fresh cases per function and precision with fixed randomness."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    options = parser.parse_args()
    oracle = module(ROOT / "tools/oracle/gen_fixtures.py")
    upstream = module(options.upstream_src) if options.upstream_src else None
    oracle.mpmath.mp.dps = oracle.DPS
    rng = random.Random(20261206)
    destination = ROOT / "tests/sverif/generated/fresh_points.tsv"
    rows = []
    for kind in ("f64", "f32"):
        with (ROOT / f"tests/fixtures/finite{'_f32' if kind == 'f32' else ''}.tsv").open() as source:
            fixtures = list(csv.DictReader((line for line in source if not line.startswith("#")), delimiter="\t"))
        seen = {(r["function"], r["when"], tuple(float(v) for v in r["args"].split(","))) for r in fixtures}
        for name, (fo, fs, skind, integer, kmin, scale, _) in oracle.FUNCS.items():
            bases = [r for r in fixtures if r["function"] == name and not r["o"].startswith("err:")]
            count = 0
            for attempt in range(300):
                base = bases[(attempt * 7) % len(bases)]
                args = [float(v) for v in base["args"].split(",")]
                choices = [i for i, v in enumerate(args) if i not in integer and v != 0]
                if not choices:
                    continue
                if name in {"fv", "pv", "pmt", "annuity_pv", "annuity_fv", "sinking_fund_payment", "schedule", "balance_after", "total_interest", "total_paid"}:
                    choices = [i for i in choices if i >= 2]
                if name in {"growing_annuity_pv"}:
                    choices = [i for i in choices if i >= 3]
                if name in {"ipmt", "ppmt"}:
                    choices = [i for i in choices if i >= 3]
                if name == "rate":
                    choices = [i for i in choices if i != 0]
                if not choices:
                    continue
                index = rng.choice(choices)
                args[index] *= rng.uniform(0.97, 1.03)
                args = oracle.round_args(args, set(integer), kind)
                args = [int(v) if i in integer else oracle.M(v) for i, v in enumerate(args)]
                key = (name, base["when"], tuple(float(v) for v in args))
                if key in seen:
                    continue
                when = int(base["when"] == "begin")
                try:
                    values = oracle.as_list(fo(args, when))
                    oracle.check_route_s((name, args, when), fs, skind, values, base["when"])
                    scales = oracle.row_scale((name, args, when), fo, scale, set(integer), values)
                except (oracle.FixtureError, ValueError, ZeroDivisionError):
                    continue
                if not all(oracle.mpmath.isfinite(v) and abs(v) < oracle.MAXV[kind] / oracle.NEAR_OVERFLOW for v in values + scales):
                    continue
                reference = oracle.np_matrix(name, args, kind) if name in oracle.VEC and name != "schedule" or name == "determinant" else None
                if upstream and hasattr(upstream, name) and name in {"fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt"}:
                    reference = [getattr(upstream, name)(*[float(v) for v in args], when=when)]
                encode = lambda vs: ",".join(format(float(v), ".17g") for v in vs)
                rows.append([kind, name, str(count), base["when"], encode(args), encode(values), encode(scales), str(kmin), encode(reference) if reference is not None else "-"])
                seen.add(key)
                count += 1
                if count == 6:
                    break
            if count != 6:
                raise RuntimeError(f"only {count} fresh points for {name} {kind}")
    header = f"# generator: tools/sverif/fresh_points.py {datetime.date.today()} mpmath {oracle.mpmath.__version__} upstream {'source' if upstream else 'none'}\n"
    destination.write_text(header + "type\tfunction\tcase\twhen\targs\to\tscale\tk\tx\n" + "\n".join("\t".join(row) for row in rows) + "\n")


if __name__ == "__main__":
    main()
