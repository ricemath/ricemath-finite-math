# Copyright (c) 2026 Kevin J. Rice
# pyright: reportOverlappingOverload=false
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from datetime import date
from enum import IntEnum
from fractions import Fraction
from typing import (
    Any,
    Literal,
    NamedTuple,
    Protocol,
    SupportsFloat,
    TypeAlias,
    overload,
)

from ._errors import FiniteMathError as FiniteMathError
from ._errors import InvalidInputError as InvalidInputError
from ._errors import LengthMismatchError as LengthMismatchError
from ._errors import NoSolutionError as NoSolutionError
from ._errors import NoValueError as NoValueError
from ._errors import SingularError as SingularError
from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._scalar import Period as Period

RealInput: TypeAlias = float | int | Fraction | SupportsFloat

__version__: str

class NearLimitWarning(UserWarning): ...

class Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

class When(IntEnum):
    END = 0
    BEGIN = 1

@overload
def fv(rate: RealInput, nper: RealInput, pmt: RealInput, pv: RealInput, when: int = 0) -> float: ...
@overload
def fv(
    rate: RealInput | Measured,
    nper: RealInput | Measured,
    pmt: RealInput | Measured,
    pv: RealInput | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def fv_f32(rate: float, nper: float, pmt: float, pv: float, when: int = 0) -> float: ...
@overload
def fv_f32(
    rate: float | Measured,
    nper: float | Measured,
    pmt: float | Measured,
    pv: float | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def pv(rate: RealInput, nper: RealInput, pmt: RealInput, fv: RealInput, when: int = 0) -> float: ...
@overload
def pv(
    rate: RealInput | Measured,
    nper: RealInput | Measured,
    pmt: RealInput | Measured,
    fv: RealInput | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def pv_f32(rate: float, nper: float, pmt: float, fv: float, when: int = 0) -> float: ...
@overload
def pv_f32(
    rate: float | Measured,
    nper: float | Measured,
    pmt: float | Measured,
    fv: float | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def pmt(rate: RealInput, nper: RealInput, pv: RealInput, fv: RealInput, when: int = 0) -> float: ...
@overload
def pmt(
    rate: RealInput | Measured,
    nper: RealInput | Measured,
    pv: RealInput | Measured,
    fv: RealInput | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def pmt_f32(rate: float, nper: float, pv: float, fv: float, when: int = 0) -> float: ...
@overload
def pmt_f32(
    rate: float | Measured,
    nper: float | Measured,
    pv: float | Measured,
    fv: float | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def nper(rate: RealInput, pmt: RealInput, pv: RealInput, fv: RealInput, when: int = 0) -> float: ...
@overload
def nper(
    rate: RealInput | Measured,
    pmt: RealInput | Measured,
    pv: RealInput | Measured,
    fv: RealInput | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def nper_f32(rate: float, pmt: float, pv: float, fv: float, when: int = 0) -> float: ...
@overload
def nper_f32(
    rate: float | Measured,
    pmt: float | Measured,
    pv: float | Measured,
    fv: float | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def rate(nper: RealInput, pmt: RealInput, pv: RealInput, fv: RealInput, when: int = 0) -> float: ...
@overload
def rate(
    nper: RealInput | Measured,
    pmt: RealInput | Measured,
    pv: RealInput | Measured,
    fv: RealInput | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def rate_f32(nper: float, pmt: float, pv: float, fv: float, when: int = 0) -> float: ...
@overload
def rate_f32(
    nper: float | Measured,
    pmt: float | Measured,
    pv: float | Measured,
    fv: float | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def ipmt(
    rate: RealInput, per: int, nper: RealInput, pv: RealInput, fv: RealInput, when: int = 0
) -> float: ...
@overload
def ipmt(
    rate: RealInput | Measured,
    per: int,
    nper: RealInput | Measured,
    pv: RealInput | Measured,
    fv: RealInput | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def ipmt_f32(rate: float, per: int, nper: float, pv: float, fv: float, when: int = 0) -> float: ...
@overload
def ipmt_f32(
    rate: float | Measured,
    per: int,
    nper: float | Measured,
    pv: float | Measured,
    fv: float | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def ppmt(
    rate: RealInput, per: int, nper: RealInput, pv: RealInput, fv: RealInput, when: int = 0
) -> float: ...
@overload
def ppmt(
    rate: RealInput | Measured,
    per: int,
    nper: RealInput | Measured,
    pv: RealInput | Measured,
    fv: RealInput | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def ppmt_f32(rate: float, per: int, nper: float, pv: float, fv: float, when: int = 0) -> float: ...
@overload
def ppmt_f32(
    rate: float | Measured,
    per: int,
    nper: float | Measured,
    pv: float | Measured,
    fv: float | Measured,
    when: int = 0,
) -> Measured: ...
@overload
def simple_interest(principal: RealInput, rate: RealInput, time: RealInput) -> float: ...
@overload
def simple_interest(
    principal: RealInput | Measured, rate: RealInput | Measured, time: RealInput | Measured
) -> Measured: ...
@overload
def simple_interest_f32(principal: float, rate: float, time: float) -> float: ...
@overload
def simple_interest_f32(
    principal: float | Measured, rate: float | Measured, time: float | Measured
) -> Measured: ...
@overload
def compound_amount(
    principal: RealInput, annual_rate: RealInput, periods_per_year: int, years: RealInput
) -> float: ...
@overload
def compound_amount(
    principal: RealInput | Measured,
    annual_rate: RealInput | Measured,
    periods_per_year: int,
    years: RealInput | Measured,
) -> Measured: ...
@overload
def compound_amount_f32(
    principal: float, annual_rate: float, periods_per_year: int, years: float
) -> float: ...
@overload
def compound_amount_f32(
    principal: float | Measured,
    annual_rate: float | Measured,
    periods_per_year: int,
    years: float | Measured,
) -> Measured: ...
@overload
def continuous_amount(principal: RealInput, annual_rate: RealInput, years: RealInput) -> float: ...
@overload
def continuous_amount(
    principal: RealInput | Measured, annual_rate: RealInput | Measured, years: RealInput | Measured
) -> Measured: ...
@overload
def continuous_amount_f32(principal: float, annual_rate: float, years: float) -> float: ...
@overload
def continuous_amount_f32(
    principal: float | Measured, annual_rate: float | Measured, years: float | Measured
) -> Measured: ...
@overload
def effective_rate(nominal_rate: RealInput, periods_per_year: int) -> float: ...
@overload
def effective_rate(nominal_rate: RealInput | Measured, periods_per_year: int) -> Measured: ...
@overload
def effective_rate_f32(nominal_rate: float, periods_per_year: int) -> float: ...
@overload
def effective_rate_f32(nominal_rate: float | Measured, periods_per_year: int) -> Measured: ...
@overload
def nominal_rate(effective_rate: RealInput, periods_per_year: int) -> float: ...
@overload
def nominal_rate(effective_rate: RealInput | Measured, periods_per_year: int) -> Measured: ...
@overload
def nominal_rate_f32(effective_rate: float, periods_per_year: int) -> float: ...
@overload
def nominal_rate_f32(effective_rate: float | Measured, periods_per_year: int) -> Measured: ...
@overload
def time_to_multiple(rate: RealInput, multiple: RealInput) -> float: ...
@overload
def time_to_multiple(rate: RealInput | Measured, multiple: RealInput | Measured) -> Measured: ...
@overload
def time_to_multiple_f32(rate: float, multiple: float) -> float: ...
@overload
def time_to_multiple_f32(rate: float | Measured, multiple: float | Measured) -> Measured: ...
@overload
def annuity_pv(rate: RealInput, nper: RealInput, payment: RealInput, when: When = ...) -> float: ...
@overload
def annuity_pv(
    rate: RealInput | Measured,
    nper: RealInput | Measured,
    payment: RealInput | Measured,
    when: When = ...,
) -> Measured: ...
@overload
def annuity_pv_f32(rate: float, nper: float, payment: float, when: When = ...) -> float: ...
@overload
def annuity_pv_f32(
    rate: float | Measured,
    nper: float | Measured,
    payment: float | Measured,
    when: When = ...,
) -> Measured: ...
@overload
def annuity_fv(rate: RealInput, nper: RealInput, payment: RealInput, when: When = ...) -> float: ...
@overload
def annuity_fv(
    rate: RealInput | Measured,
    nper: RealInput | Measured,
    payment: RealInput | Measured,
    when: When = ...,
) -> Measured: ...
@overload
def annuity_fv_f32(rate: float, nper: float, payment: float, when: When = ...) -> float: ...
@overload
def annuity_fv_f32(
    rate: float | Measured,
    nper: float | Measured,
    payment: float | Measured,
    when: When = ...,
) -> Measured: ...
@overload
def growing_annuity_pv(
    rate: RealInput, growth: RealInput, nper: RealInput, payment: RealInput
) -> float: ...
@overload
def growing_annuity_pv(
    rate: RealInput | Measured,
    growth: RealInput | Measured,
    nper: RealInput | Measured,
    payment: RealInput | Measured,
) -> Measured: ...
@overload
def growing_annuity_pv_f32(rate: float, growth: float, nper: float, payment: float) -> float: ...
@overload
def growing_annuity_pv_f32(
    rate: float | Measured,
    growth: float | Measured,
    nper: float | Measured,
    payment: float | Measured,
) -> Measured: ...
@overload
def perpetuity(rate: RealInput, payment: RealInput, when: When = ...) -> float: ...
@overload
def perpetuity(
    rate: RealInput | Measured, payment: RealInput | Measured, when: When = ...
) -> Measured: ...
@overload
def perpetuity_f32(rate: float, payment: float, when: When = ...) -> float: ...
@overload
def perpetuity_f32(
    rate: float | Measured, payment: float | Measured, when: When = ...
) -> Measured: ...
@overload
def growing_perpetuity(rate: RealInput, growth: RealInput, payment: RealInput) -> float: ...
@overload
def growing_perpetuity(
    rate: RealInput | Measured, growth: RealInput | Measured, payment: RealInput | Measured
) -> Measured: ...
@overload
def growing_perpetuity_f32(rate: float, growth: float, payment: float) -> float: ...
@overload
def growing_perpetuity_f32(
    rate: float | Measured, growth: float | Measured, payment: float | Measured
) -> Measured: ...
@overload
def sinking_fund_payment(
    rate: RealInput, nper: RealInput, future_value: RealInput, when: When = ...
) -> float: ...
@overload
def sinking_fund_payment(
    rate: RealInput | Measured,
    nper: RealInput | Measured,
    future_value: RealInput | Measured,
    when: When = ...,
) -> Measured: ...
@overload
def sinking_fund_payment_f32(
    rate: float, nper: float, future_value: float, when: When = ...
) -> float: ...
@overload
def sinking_fund_payment_f32(
    rate: float | Measured,
    nper: float | Measured,
    future_value: float | Measured,
    when: When = ...,
) -> Measured: ...
@overload
def straight_line(cost: RealInput, salvage: RealInput, life: int) -> float: ...
@overload
def straight_line(
    cost: RealInput | Measured, salvage: RealInput | Measured, life: int
) -> Measured: ...
@overload
def straight_line_f32(cost: float, salvage: float, life: int) -> float: ...
@overload
def straight_line_f32(cost: float | Measured, salvage: float | Measured, life: int) -> Measured: ...
@overload
def declining_balance(cost: RealInput, salvage: RealInput, life: int, period: int) -> float: ...
@overload
def declining_balance(
    cost: RealInput | Measured, salvage: RealInput | Measured, life: int, period: int
) -> Measured: ...
@overload
def declining_balance_f32(cost: float, salvage: float, life: int, period: int) -> float: ...
@overload
def declining_balance_f32(
    cost: float | Measured, salvage: float | Measured, life: int, period: int
) -> Measured: ...
@overload
def double_declining_balance(
    cost: RealInput, salvage: RealInput, life: int, period: int
) -> float: ...
@overload
def double_declining_balance(
    cost: RealInput | Measured, salvage: RealInput | Measured, life: int, period: int
) -> Measured: ...
@overload
def double_declining_balance_f32(cost: float, salvage: float, life: int, period: int) -> float: ...
@overload
def double_declining_balance_f32(
    cost: float | Measured, salvage: float | Measured, life: int, period: int
) -> Measured: ...
@overload
def sum_of_years_digits(cost: RealInput, salvage: RealInput, life: int, period: int) -> float: ...
@overload
def sum_of_years_digits(
    cost: RealInput | Measured, salvage: RealInput | Measured, life: int, period: int
) -> Measured: ...
@overload
def sum_of_years_digits_f32(cost: float, salvage: float, life: int, period: int) -> float: ...
@overload
def sum_of_years_digits_f32(
    cost: float | Measured, salvage: float | Measured, life: int, period: int
) -> Measured: ...
@overload
def balance_after(rate: RealInput, nper: int, principal: RealInput, k: int) -> float: ...
@overload
def balance_after(
    rate: RealInput | Measured, nper: int, principal: RealInput | Measured, k: int
) -> Measured: ...
@overload
def balance_after_f32(rate: float, nper: int, principal: float, k: int) -> float: ...
@overload
def balance_after_f32(
    rate: float | Measured, nper: int, principal: float | Measured, k: int
) -> Measured: ...
@overload
def total_interest(rate: RealInput, nper: int, principal: RealInput) -> float: ...
@overload
def total_interest(
    rate: RealInput | Measured, nper: int, principal: RealInput | Measured
) -> Measured: ...
@overload
def total_interest_f32(rate: float, nper: int, principal: float) -> float: ...
@overload
def total_interest_f32(
    rate: float | Measured, nper: int, principal: float | Measured
) -> Measured: ...
@overload
def total_paid(rate: RealInput, nper: int, principal: RealInput) -> float: ...
@overload
def total_paid(
    rate: RealInput | Measured, nper: int, principal: RealInput | Measured
) -> Measured: ...
@overload
def total_paid_f32(rate: float, nper: int, principal: float) -> float: ...
@overload
def total_paid_f32(rate: float | Measured, nper: int, principal: float | Measured) -> Measured: ...
def schedule(rate: float, nper: int, principal: float) -> list[Period]: ...
def schedule_f32(rate: float, nper: int, principal: float) -> list[Period]: ...
def npv(rate: float, values: Sequence[float]) -> float: ...
def npv_f32(rate: float, values: Sequence[float]) -> float: ...
def irr(values: Sequence[float]) -> float: ...
def irr_f32(values: Sequence[float]) -> float: ...
def mirr(values: Sequence[float], finance_rate: float, reinvest_rate: float) -> float: ...
def mirr_f32(values: Sequence[float], finance_rate: float, reinvest_rate: float) -> float: ...
def npv_dated(rate: float, amounts: Sequence[float], times: Sequence[float]) -> float: ...
def npv_dated_f32(rate: float, amounts: Sequence[float], times: Sequence[float]) -> float: ...
def irr_dated(amounts: Sequence[float], times: Sequence[float]) -> float: ...
def irr_dated_f32(amounts: Sequence[float], times: Sequence[float]) -> float: ...
def xnpv(rate: float, amounts: Sequence[float], dates: Sequence[int | date]) -> float: ...
def xnpv_f32(rate: float, amounts: Sequence[float], dates: Sequence[int | date]) -> float: ...
def xnpv_with(
    rate: float, amounts: Sequence[float], dates: Sequence[int | date], year_days: float
) -> float: ...
def xnpv_with_f32(
    rate: float, amounts: Sequence[float], dates: Sequence[int | date], year_days: float
) -> float: ...
def xirr(amounts: Sequence[float], dates: Sequence[int | date], guess: float = 0.1) -> float: ...
def xirr_f32(
    amounts: Sequence[float], dates: Sequence[int | date], guess: float = 0.1
) -> float: ...
def xirr_all(
    amounts: Sequence[float], dates: Sequence[int | date], low: float, high: float
) -> list[float]: ...
def xirr_all_f32(
    amounts: Sequence[float], dates: Sequence[int | date], low: float, high: float
) -> list[float]: ...
def xnpv_u(
    rate: float,
    rate_std_dev: float,
    amounts: Sequence[float],
    amount_std_devs: Sequence[float],
    dates: Sequence[int | date],
) -> tuple[float, float]: ...
def xnpv_u_f32(
    rate: float,
    rate_std_dev: float,
    amounts: Sequence[float],
    amount_std_devs: Sequence[float],
    dates: Sequence[int | date],
) -> tuple[float, float]: ...
def xirr_u(
    amounts: Sequence[float],
    amount_std_devs: Sequence[float],
    dates: Sequence[int | date],
    guess: float = 0.1,
) -> tuple[float, float]: ...
def xirr_u_f32(
    amounts: Sequence[float],
    amount_std_devs: Sequence[float],
    dates: Sequence[int | date],
    guess: float = 0.1,
) -> tuple[float, float]: ...
def add(rows: int, cols: int, a: Sequence[float], b: Sequence[float]) -> list[float]: ...
def add_f32(rows: int, cols: int, a: Sequence[float], b: Sequence[float]) -> list[float]: ...
def multiply(m: int, k: int, p: int, a: Sequence[float], b: Sequence[float]) -> list[float]: ...
def multiply_f32(m: int, k: int, p: int, a: Sequence[float], b: Sequence[float]) -> list[float]: ...
def power(n: int, a: Sequence[float], e: int) -> list[float]: ...
def power_f32(n: int, a: Sequence[float], e: int) -> list[float]: ...
def determinant(n: int, a: Sequence[float]) -> float: ...
def determinant_f32(n: int, a: Sequence[float]) -> float: ...
def solve(n: int, a: Sequence[float], b: Sequence[float]) -> list[float]: ...
def solve_f32(n: int, a: Sequence[float], b: Sequence[float]) -> list[float]: ...
def inverse(n: int, a: Sequence[float]) -> list[float]: ...
def inverse_f32(n: int, a: Sequence[float]) -> list[float]: ...
def is_row_stochastic(n: int, p: Sequence[float], tol: float) -> bool: ...
def is_row_stochastic_f32(n: int, p: Sequence[float], tol: float) -> bool: ...
def distribution_after(
    n: int,
    p: Sequence[float],
    start: Sequence[float],
    steps: int,
) -> list[float]: ...
def distribution_after_f32(
    n: int,
    p: Sequence[float],
    start: Sequence[float],
    steps: int,
) -> list[float]: ...
def stationary_distribution(n: int, p: Sequence[float]) -> list[float]: ...
def stationary_distribution_f32(n: int, p: Sequence[float]) -> list[float]: ...
def fundamental_matrix(t: int, q: Sequence[float]) -> list[float]: ...
def fundamental_matrix_f32(t: int, q: Sequence[float]) -> list[float]: ...
def expected_steps(t: int, q: Sequence[float]) -> list[float]: ...
def expected_steps_f32(t: int, q: Sequence[float]) -> list[float]: ...
def absorption_probabilities(
    t: int,
    a: int,
    q: Sequence[float],
    r: Sequence[float],
) -> list[float]: ...
def absorption_probabilities_f32(
    t: int,
    a: int,
    q: Sequence[float],
    r: Sequence[float],
) -> list[float]: ...

MAXIMIZE: int
MINIMIZE: int
LE: int
EQ: int
GE: int

class LpResult(NamedTuple):
    status: str
    x: list[Any]
    objective: Any
    slack: list[Any]
    dual: list[Any]
    reduced_cost: list[Any]

def lp_solve(
    sense: int,
    cost: Sequence[float],
    a: Sequence[float],
    relations: Sequence[int],
    b: Sequence[float],
) -> LpResult: ...
def lp_solve_exact(
    sense: int,
    cost: Sequence[Any],
    a: Sequence[Any],
    relations: Sequence[int],
    b: Sequence[Any],
) -> LpResult: ...
def lp_solve_steps(
    sense: int,
    cost: Sequence[Any],
    a: Sequence[Any],
    relations: Sequence[int],
    b: Sequence[Any],
    callback: Callable[..., Any],
) -> str: ...

# Bonds and day counts.
Date: TypeAlias = tuple[int, int, int]

class Convention(IntEnum):
    THIRTY_360_BOND_BASIS = 0
    THIRTY_360_EUROPEAN = 1
    ACTUAL_360 = 2
    ACTUAL_365_FIXED = 3
    ACTUAL_364 = 4
    ACTUAL_ACTUAL_ISDA = 5
    ACTUAL_ACTUAL_ICMA = 6

class BondPrice(NamedTuple):
    dirty: float
    accrued: float
    clean: float

class BondDuration(NamedTuple):
    macaulay: float
    modified: float
    convexity: float
    price_change_1bp: float

class DayCountFactor(NamedTuple):
    numerator: int
    denominator: int
    factor: float

def bond_price(
    face: float,
    coupon_rate: float,
    frequency: int,
    periods: int,
    redemption: float,
    next_coupon_fraction: float,
    yield_rate: float,
) -> BondPrice: ...
def bond_price_f32(
    face: float,
    coupon_rate: float,
    frequency: int,
    periods: int,
    redemption: float,
    next_coupon_fraction: float,
    yield_rate: float,
) -> BondPrice: ...
def bond_yield(
    dirty_price: float,
    face: float,
    coupon_rate: float,
    frequency: int,
    periods: int,
    redemption: float,
    next_coupon_fraction: float,
) -> float: ...
def bond_yield_f32(
    dirty_price: float,
    face: float,
    coupon_rate: float,
    frequency: int,
    periods: int,
    redemption: float,
    next_coupon_fraction: float,
) -> float: ...
def bond_duration(
    face: float,
    coupon_rate: float,
    frequency: int,
    periods: int,
    redemption: float,
    next_coupon_fraction: float,
    yield_rate: float,
) -> BondDuration: ...
def bond_duration_f32(
    face: float,
    coupon_rate: float,
    frequency: int,
    periods: int,
    redemption: float,
    next_coupon_fraction: float,
    yield_rate: float,
) -> BondDuration: ...
def zero_coupon_price(
    face: RealInput, yield_rate: RealInput, frequency: int, years: RealInput
) -> float: ...
def zero_coupon_price_f32(
    face: float, yield_rate: float, frequency: int, years: float
) -> float: ...
def zero_coupon_yield(
    price: RealInput, face: RealInput, frequency: int, years: RealInput
) -> float: ...
def zero_coupon_yield_f32(price: float, face: float, frequency: int, years: float) -> float: ...
def day_count_factor(
    start: Date, end: Date, convention: int, next_coupon: Date | None = None, frequency: int = 0
) -> DayCountFactor: ...
def day_count_factor_f32(
    start: Date, end: Date, convention: int, next_coupon: Date | None = None, frequency: int = 0
) -> DayCountFactor: ...
def days_between(start: Date, end: Date) -> int: ...
def is_leap_year(year: int) -> bool: ...

# Whole loan and savings tasks in one call (f64 only; the C library has no f32 form of them).
class LoanSummary:
    payment: float
    total_paid: float
    total_interest: float
    first_interest: float
    first_principal: float
    last_payment: date
    def __init__(
        self,
        payment: float,
        total_paid: float,
        total_interest: float,
        first_interest: float,
        first_principal: float,
        last_payment: date,
    ) -> None: ...

@dataclass(frozen=True)
class LoanTerms:
    principal: float
    rate_percent_per_year: float
    payments_per_year: int
    payments: int
    fees: float = 0.0

@dataclass(frozen=True)
class LoanComparison:
    payment_a: float
    payment_b: float
    total_cost_a: float
    total_cost_b: float
    payment_difference: float
    cost_difference: float
    cheaper: Literal["first", "second", "equal"]

@dataclass(frozen=True)
class ExtraPaymentEffect:
    payment: float
    payments_before: int
    payments_after: int
    payments_saved: int
    interest_before: float
    interest_after: float
    interest_saved: float
    last_payment_amount: float

@dataclass(frozen=True)
class SavingsGoal:
    deposit: float
    total_deposits: float
    value_of_start: float
    interest_earned: float
    reached_without_deposits: bool

def loan_summary(
    principal: float,
    rate_percent_per_year: float,
    payments_per_year: int,
    payments: int,
    first_payment: date,
) -> LoanSummary: ...
def loan_compare(a: LoanTerms, b: LoanTerms) -> LoanComparison: ...
def extra_payment_effect(
    principal: float,
    rate_percent_per_year: float,
    payments_per_year: int,
    payments: int,
    extra_payment: float,
) -> ExtraPaymentEffect: ...
def savings_goal(
    target: float,
    start_balance: float,
    rate_percent_per_year: float,
    deposits_per_year: int,
    deposits: int,
    when: When = ...,
) -> SavingsGoal: ...
