"""Standard-library ctypes bindings for ricemath finite math."""

from ._errors import (
    FiniteMathError,
    InvalidInputError,
    LengthMismatchError,
    NoSolutionError,
    NoValueError,
    SingularError,
)
from ._native import LIB, LibraryNotFoundError
from ._tvm import (
    When,
    fv,
    fv_f32,
    ipmt,
    ipmt_f32,
    nper,
    nper_f32,
    pmt,
    pmt_f32,
    ppmt,
    ppmt_f32,
    pv,
    pv_f32,
    rate,
    rate_f32,
)

__version__: str = LIB.rm_finite_version().decode()
__all__ = [
    "FiniteMathError",
    "InvalidInputError",
    "LengthMismatchError",
    "LibraryNotFoundError",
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
