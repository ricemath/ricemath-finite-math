# Copyright (c) 2026 Kevin J. Rice

from typing import ClassVar

__all__ = [
    "FiniteMathError",
    "InvalidInputError",
    "LengthMismatchError",
    "NoSolutionError",
    "NoValueError",
    "SingularError",
    "When",
    "__version__",
    "fv",
    "fv_f32",
    "ipmt",
    "ipmt_f32",
    "nper",
    "nper_f32",
    "pmt",
    "pmt_f32",
    "ppmt",
    "ppmt_f32",
    "pv",
    "pv_f32",
    "rate",
    "rate_f32",
]
__version__: str

class FiniteMathError(Exception):
    status: int
    status_name: str
    name: str
    reason: str
    expected: int
    found: int

class InvalidInputError(FiniteMathError): ...
class LengthMismatchError(FiniteMathError): ...
class SingularError(FiniteMathError): ...
class NoValueError(FiniteMathError): ...
class NoSolutionError(FiniteMathError): ...

class When:
    END: ClassVar[When]
    BEGIN: ClassVar[When]

def fv(rate: float, nper: float, pmt: float, pv: float, when: When = ...) -> float: ...
def fv_f32(rate: float, nper: float, pmt: float, pv: float, when: When = ...) -> float: ...
def pv(rate: float, nper: float, pmt: float, fv: float, when: When = ...) -> float: ...
def pv_f32(rate: float, nper: float, pmt: float, fv: float, when: When = ...) -> float: ...
def pmt(rate: float, nper: float, pv: float, fv: float, when: When = ...) -> float: ...
def pmt_f32(rate: float, nper: float, pv: float, fv: float, when: When = ...) -> float: ...
def nper(rate: float, pmt: float, pv: float, fv: float, when: When = ...) -> float: ...
def nper_f32(rate: float, pmt: float, pv: float, fv: float, when: When = ...) -> float: ...
def rate(nper: float, pmt: float, pv: float, fv: float, when: When = ...) -> float: ...
def rate_f32(nper: float, pmt: float, pv: float, fv: float, when: When = ...) -> float: ...
def ipmt(rate: float, per: int, nper: float, pv: float, fv: float, when: When = ...) -> float: ...
def ipmt_f32(
    rate: float,
    per: int,
    nper: float,
    pv: float,
    fv: float,
    when: When = ...,
) -> float: ...
def ppmt(rate: float, per: int, nper: float, pv: float, fv: float, when: When = ...) -> float: ...
def ppmt_f32(
    rate: float,
    per: int,
    nper: float,
    pv: float,
    fv: float,
    when: When = ...,
) -> float: ...
