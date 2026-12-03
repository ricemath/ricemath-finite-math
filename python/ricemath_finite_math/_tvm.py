# Copyright (c) 2026 Kevin J. Rice
"""Time-value functions with signatures derived from C argument names."""

import ctypes
from collections.abc import Callable
from enum import IntEnum
from inspect import Parameter as P
from inspect import Signature

from ._errors import check
from ._native import ARGUMENTS, LIB, ErrorDetail


class When(IntEnum):
    """Select payments at the end or beginning of each period."""

    END = 0
    BEGIN = 1


def _function(name: str, arguments: tuple[str, ...], *, f32: bool) -> Callable[..., float]:
    scalar = ctypes.c_float if f32 else ctypes.c_double
    annotations = {arg: {"per": int, "when": When}.get(arg, float) for arg in arguments[:-1]}
    signature = Signature(
        [
            P(
                arg,
                P.POSITIONAL_OR_KEYWORD,
                annotation=annotations[arg],
                default=When.END if arg == "when" else P.empty,
            )
            for arg in arguments[:-1]
        ],
        return_annotation=float,
    )

    def call(*args: float, **kwargs: float) -> float:
        """Compute with one fresh output and one fresh detail structure."""
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        values = bound.arguments
        if values["when"] not in (0, 1):
            message = "when must be 0 or 1"
            raise ValueError(message)
        if "per" in values and (
            not isinstance(values["per"], int) or not 0 <= values["per"] < 2**32
        ):
            message = "per must be an integer in 0..2**32"
            raise ValueError(message)
        out, detail = scalar(), ErrorDetail()
        values["when"] = int(values["when"])
        output = (ctypes.byref(out), ctypes.byref(detail))
        code = getattr(LIB, "rm_finite_" + name)(*bound.args, *output)
        check(code, arguments, detail)
        return out.value

    call.__name__ = call.__qualname__ = name
    call.__annotations__ = annotations | {"return": float}
    call.__dict__["__signature__"] = signature
    return call


for _name, _arguments in ARGUMENTS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _function(_name + _suffix, _arguments, f32=bool(_suffix))
