# Copyright (c) 2026 Kevin J. Rice
"""Scalar functions and immutable amortization records over the C ABI."""

import ctypes
from collections.abc import Callable
from dataclasses import dataclass
from inspect import Parameter, Signature

from . import _native as c
from ._errors import check
from ._tvm import When


@dataclass(frozen=True)
class Period:
    """One amortization payment and the remaining balance."""

    number: int
    payment: float
    interest: float
    principal: float
    balance: float


def _function(name: str, arguments: tuple[str, ...], *, f32: bool) -> Callable:
    native = getattr(c.LIB, "rm_finite_" + name)
    annotations = {
        arg: int if typ is ctypes.c_uint32 else When if arg == "when" else float
        for arg, typ in zip(arguments[:-1], native.argtypes, strict=False)
    }
    parameters = [
        Parameter(
            arg,
            Parameter.POSITIONAL_OR_KEYWORD,
            annotation=annotation,
            default=When.END if arg == "when" else Parameter.empty,
        )
        for arg, annotation in annotations.items()
    ]
    is_schedule = name.removesuffix("_f32") == "schedule"
    result_type = list[Period] if is_schedule else float
    signature = Signature(parameters, return_annotation=result_type)

    def call(*args: float, **kwargs: float) -> float | list[Period]:
        """Validate integer inputs, then use fresh caller-owned outputs and detail."""
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        for arg, value in bound.arguments.items():
            if annotations[arg] is int and (not isinstance(value, int) or not 0 <= value < 2**32):
                message = f"{arg} must be an integer in 0..2**32"
                raise ValueError(message)
            if arg == "when":
                if value not in (0, 1):
                    message = "when must be 0 or 1"
                    raise ValueError(message)
                bound.arguments[arg] = int(value)
        scalar = ctypes.c_float if f32 else ctypes.c_double
        record = c.PeriodF32 if f32 else c.Period
        out = (record * bound.arguments["nper"])() if is_schedule else scalar()
        detail = c.ErrorDetail()
        code = getattr(c.LIB, "rm_finite_" + name)(
            *bound.args, out if is_schedule else ctypes.byref(out), ctypes.byref(detail)
        )
        check(code, arguments, detail)
        if is_schedule:
            return [Period(p.number, p.payment, p.interest, p.principal, p.balance) for p in out]
        return out.value

    call.__name__ = call.__qualname__ = name
    call.__annotations__ = annotations | {"return": result_type}
    call.__dict__["__signature__"] = signature
    return call


for _name, _arguments in c.SCALAR_ARGUMENTS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _function(_name + _suffix, _arguments, f32=bool(_suffix))
