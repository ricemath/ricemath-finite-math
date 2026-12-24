# Copyright (c) 2026 Kevin J. Rice
"""Compute a loan, future value, cash-flow return and stationary distribution."""

import sys

import pyrmathfinitemath as fm

sys.stdout.write(f"pmt: {fm.pmt(0.05 / 12, 360, 200000, 0):.15g}\n")
sys.stdout.write(f"fv_f32: {fm.fv_f32(0.05 / 12, 120, -100, -100):g}\n")
sys.stdout.write(f"irr: {fm.irr([-100, 39, 59, 55, 20]):.15g}\n")
for period in fm.schedule(0.01, 3, 1000):
    sys.stdout.write(
        f"period {period.number}: {period.payment:.15g} {period.interest:.15g} "
        f"{period.principal:.15g} {period.balance:.15g}\n",
    )
stationary = fm.stationary_distribution(2, [0.9, 0.1, 0.5, 0.5])
sys.stdout.write(
    f"stationary_distribution: {stationary[0]:.15g} {stationary[1]:.15g}\n"
)
try:
    fm.fv(-1, 120, -100, -100)
except fm.InvalidInputError as error:
    sys.stdout.write(
        f"fv error: {error.status} {error.status_name} {error.name}: {error.reason}\n"
    )
