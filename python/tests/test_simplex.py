# Copyright (c) 2026 Kevin J. Rice
"""Given the shared simplex reference cases, when solved through ctypes, then results agree."""

from fractions import Fraction
from pathlib import Path

import pytest
from pyrmathfinitemath import _simplex as fm

CASES = Path(__file__).resolve().parents[2] / "tests" / "data" / "simplex_cases.tsv"
REL = {"<=": -1, "=": 0, ">=": 1}


def cases() -> list[tuple]:
    """Parse the reference file in place."""
    out = []
    for line in CASES.read_text().splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        out.append(
            (
                f[0],
                0 if f[1] == "max" else 1,
                [Fraction(t) for t in f[4].split()],
                [Fraction(t) for t in f[5].split()],
                [REL[t] for t in f[6].split()],
                [Fraction(t) for t in f[7].split()],
                f[8],
            )
        )
    return out


def test_reference_cases_exact_and_double() -> None:
    """Given each reference case, when solved exactly and in doubles, then status and objective agree."""
    count = 0
    for kind, sense, c, a, rel, b, want in cases():
        exact = fm.lp_solve_exact(sense, c, a, rel, b)
        assert exact.status == {"opt": "optimal"}.get(kind, kind)
        if kind == "opt":
            assert exact.objective == Fraction(want)
            assert len(exact.x) == len(c)
            assert len(exact.slack) == len(b)
            assert len(exact.dual) == len(b)
            assert len(exact.reduced_cost) == len(c)
        count += 1
        if any(v.denominator & (v.denominator - 1) for v in (*c, *a, *b)):
            continue  # a float with a non-binary denominator can overflow i128 (documented)
        dbl = fm.lp_solve(
            sense,
            [float(v) for v in c],
            [float(v) for v in a],
            rel,
            [float(v) for v in b],
        )
        assert dbl.status == exact.status
        if kind == "opt":
            assert dbl.objective == pytest.approx(
                float(Fraction(want)), rel=1e-9, abs=1e-9
            )
    assert count >= 120


def test_steps_see_every_tableau_and_callback_error_stays_python() -> None:
    """Given the textbook problem, when stepped, then tableaus arrive; a callback error is re-raised."""
    args = (1, [3, 5], [1, 0, 0, 2, 3, 2], [-1, -1, -1], [4, 12, 18])
    seen = []
    status = fm.lp_solve_steps(1 - 1, *args[1:], lambda *t: seen.append(t) or 0)
    assert status == "optimal"
    assert len(seen) >= 2
    assert all(isinstance(v, Fraction) for v in seen[0][3])

    def boom(*_t: object) -> int:
        message = "boom"
        raise RuntimeError(message)

    with pytest.raises(RuntimeError, match="boom"):
        fm.lp_solve_steps(0, *args[1:], boom)
    with pytest.raises(fm.FiniteMathError):
        fm.lp_solve_steps(0, *args[1:], lambda *_t: 1)


def test_invalid_input() -> None:
    """Given a wrong matrix length, when solved, then InvalidInputError is raised."""
    with pytest.raises(fm.InvalidInputError):
        fm.lp_solve_exact(0, [1], [1, 2], [-1], [1])
    with pytest.raises(fm.InvalidInputError):
        fm.lp_solve(0, [1.0], [1.0], [7], [1.0])
