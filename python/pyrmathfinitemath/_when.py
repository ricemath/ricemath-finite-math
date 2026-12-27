# Copyright (c) 2026 Kevin J. Rice
"""The one When enum, shared by the ctypes layer and the compiled layer."""

from enum import IntEnum


class When(IntEnum):
    """Select payments at the end or beginning of each period."""

    END = 0
    BEGIN = 1
