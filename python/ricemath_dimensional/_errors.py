"""Translate caller-owned C details into typed Python exceptions."""

import ctypes as ct
from enum import IntEnum

from ._native import LIB

ErrorKind = IntEnum(
    "ErrorKind", "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR", start=0
)


class DimensionalError(Exception):
    """A C status with its field, reason, position and optional numeric details."""

    def __init__(self, status: int, detail: ct.Structure) -> None:
        """Copy the details so no exception borrows mutable C storage."""
        self.status = status
        self.kind = ErrorKind(status & 255) if status & 255 <= 5 else status & 255
        self.kind_name = LIB.rm_dimensional_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value")
        ):
            if detail.set & (1 << bit):
                setattr(self, field, getattr(detail, field))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(DimensionalError, ValueError):
    """An argument violates a core input rule."""


class NoValueError(DimensionalError, ArithmeticError):
    """The mathematical result cannot be represented."""


class NullPointerError(DimensionalError):
    """A required C pointer is null."""


class PanicError(DimensionalError):
    """The C boundary caught a Rust panic."""


class UnknownError(DimensionalError):
    """The C boundary reported an unknown failure."""


def check(code: int, detail: ct.Structure) -> None:
    """Raise the exception corresponding to this call's status and detail."""
    if code:
        names = (
            "DimensionalError InvalidInputError NoValueError "
            "NullPointerError PanicError UnknownError"
        )
        raise globals()[names.split()[min(code & 255, 5)]](code, detail)
