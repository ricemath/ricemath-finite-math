# Copyright (c) 2026 Kevin J. Rice
"""Matrix and Markov functions with checked shapes and caller-owned buffers."""

import ctypes
from collections.abc import Callable, Sequence
from inspect import Parameter, Signature

from . import _native as c
from . import _uncertain
from ._errors import InvalidInputError, LengthMismatchError, check


def _lengths(name: str, values: dict) -> dict[str, int]:
    n = values.get("n", values.get("t", 1))
    square = n * n
    layouts = {
        "add": lambda: dict.fromkeys(
            ("a", "b", "out"), values["rows"] * values["cols"]
        ),
        "multiply": lambda: {
            "a": values["m"] * values["k"],
            "b": values["k"] * values["p"],
            "out": values["m"] * values["p"],
        },
        "power": lambda: {"a": square, "out": square, "work": 2 * square},
        "determinant": lambda: {"a": square, "work": square, "out": 1},
        "solve": lambda: {"a": square, "b": n, "x": n, "work": square},
        "inverse": lambda: {"a": square, "out": square, "work": square},
        "is_row_stochastic": lambda: {"p": square, "out": 1},
        "distribution_after": lambda: {"p": square, "start": n, "out": n, "work": n},
        "stationary_distribution": lambda: {
            "p": square,
            "out": n,
            "work": 2 * square + n,
        },
        "fundamental_matrix": lambda: {"q": square, "out": square, "work": 2 * square},
        "expected_steps": lambda: {"q": square, "out": n, "work": 2 * square + n},
        "absorption_probabilities": lambda: {
            "q": square,
            "r": n * values["a"],
            "out": n * values["a"],
            "work": 3 * square,
        },
    }
    return layouts[name]()


def _check_sizes(inputs: list[str], types: dict, values: dict) -> None:
    """Reject size arguments that are not integers in range."""
    for arg in inputs:
        if types[arg] is not ctypes.c_size_t:
            continue
        value = values[arg]
        if not isinstance(value, int):
            message = f"{arg} must be an integer"
            raise TypeError(message)
        if value < 1:
            raise InvalidInputError(arg, "must be at least 1")
        if value >= 2 ** (ctypes.sizeof(ctypes.c_size_t) * 8):
            message = f"{arg} exceeds size_t"
            raise OverflowError(message)


def _check_lengths(inputs: list[str], types: dict, values: dict, lengths: dict) -> None:
    """Check each array length and each 32-bit integer argument."""
    for arg in inputs:
        if arg in lengths and len(values[arg]) != lengths[arg]:
            raise LengthMismatchError(arg, lengths[arg], len(values[arg]))
        if types[arg] is ctypes.c_uint32 and (
            not isinstance(values[arg], int) or not 0 <= values[arg] < 2**32
        ):
            message = f"{arg} must be an integer in 0..2**32"
            raise ValueError(message)


def _annotations(inputs: list[str], types: dict) -> dict:
    """Map each input to its Python type."""
    return {
        arg: int
        if types[arg] in (ctypes.c_size_t, ctypes.c_uint32)
        else float
        if arg == "tol"
        else Sequence[float]
        for arg in inputs
    }


def _function(name: str, arguments: tuple[str, ...], *, f32: bool) -> Callable:
    scalar = ctypes.c_float if f32 else ctypes.c_double
    native_name = name + ("_f32" if f32 else "")
    native = getattr(c.LIB, "rm_finite_" + native_name)
    types = dict(zip(arguments, native.argtypes, strict=False))
    inputs = [arg for arg in arguments if arg not in ("out", "x", "work")]
    annotations = _annotations(inputs, types)
    result_type = (
        bool
        if name == "is_row_stochastic"
        else float
        if name == "determinant"
        else list[float]
    )
    signature = Signature(
        [
            Parameter(arg, Parameter.POSITIONAL_OR_KEYWORD, annotation=annotations[arg])
            for arg in inputs
        ],
        return_annotation=result_type,
    )

    def call(*args: object, **kwargs: object) -> float | bool | list[float]:
        """Check dimensions and exact input lengths before allocating C arrays."""
        values = signature.bind(*args, **kwargs).arguments
        _check_sizes(inputs, types, values)
        lengths = _lengths(name, values)
        _check_lengths(inputs, types, values, lengths)
        try:
            buffers = {
                arg: (scalar * length)(*values[arg])
                if arg in values
                else (
                    (ctypes.c_int32 if result_type is bool and arg == "out" else scalar)
                    * length
                )()
                for arg, length in lengths.items()
            }
        except TypeError:
            for arg in lengths:
                if arg in values:
                    _uncertain.reject_measured_array(native_name, values[arg])
            raise
        detail = c.ErrorDetail()
        code = getattr(c.LIB, "rm_finite_" + native_name)(
            *(buffers[arg] if arg in buffers else values[arg] for arg in arguments),
            ctypes.byref(detail),
        )
        check(code, arguments, detail)
        out = buffers["x" if name == "solve" else "out"]
        return result_type(out[0]) if result_type in (float, bool) else list(out)

    call.__name__ = call.__qualname__ = native_name
    call.__annotations__ = annotations | {"return": result_type}
    call.__dict__["__signature__"] = signature
    return call


for _name, _arguments in c.MATRIX_ARGUMENTS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _function(_name, _arguments, f32=bool(_suffix))
