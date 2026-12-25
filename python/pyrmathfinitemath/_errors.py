# Copyright (c) 2026 Kevin J. Rice
"""Exceptions decoded from a code and its optional per-call details."""

from ._native import LIB, RM_FINITE_DETAIL_EXPECTED, RM_FINITE_DETAIL_FOUND, ErrorDetail


class FiniteMathError(Exception):
    """A C error kind, argument name and optional explanation."""

    status: int = 0

    def __init__(self, name: str = "", reason: str = "") -> None:
        """Construct an error without making a failing C call."""
        self.name, self.reason = name, reason
        self.status_name: str = LIB.rm_finite_error_kind_name(self.status).decode()
        super().__init__(f"{self.status_name}: {name}: {reason}")


class InvalidInputError(FiniteMathError):
    """An input violates its domain."""

    status = 1


class LengthMismatchError(FiniteMathError):
    """An array has an unexpected length."""

    status = 2

    def __init__(self, name: str, expected: int, found: int, reason: str = "") -> None:
        """Retain lengths supplied by Python or by a per-call C detail."""
        self.expected, self.found = expected, found
        super().__init__(name, reason)


class SingularError(FiniteMathError):
    """A matrix is singular."""

    status = 3


class NoValueError(FiniteMathError):
    """The formula has no finite result."""

    status = 4


class NoSolutionError(FiniteMathError):
    """The solver found no solution."""

    status = 5


def check(
    code: int, argument_names: tuple[str, ...], detail: ErrorDetail | None = None
) -> None:
    """Raise from this code; read detail only when supplied for this call."""
    if code == 0:
        return
    kind = LIB.rm_finite_error_kind(code)
    position = (code >> 8) - 1
    name = argument_names[position] if 0 <= position < len(argument_names) else ""
    reason = detail.reason.decode() if detail is not None else ""
    classes = {
        1: InvalidInputError,
        3: SingularError,
        4: NoValueError,
        5: NoSolutionError,
    }
    if kind == LengthMismatchError.status:
        expected = (
            detail.expected
            if detail is not None and detail.set & RM_FINITE_DETAIL_EXPECTED
            else 0
        )
        found = (
            detail.found
            if detail is not None and detail.set & RM_FINITE_DETAIL_FOUND
            else 0
        )
        error = LengthMismatchError(name, expected, found, reason)
    else:
        error = classes.get(kind, FiniteMathError)(name, reason)
    error.status = kind
    error.status_name = LIB.rm_finite_error_kind_name(kind).decode()
    error.args = (f"{error.status_name}: {name}: {reason}",)
    raise error
