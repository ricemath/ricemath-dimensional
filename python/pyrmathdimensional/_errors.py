"""Translate caller-owned C details into typed Python exceptions."""

import ctypes as ct
from enum import IntEnum

from ._native import LIB


class ErrorKind(IntEnum):
    """The status kinds of the C library, numbered as in the C header."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class DimensionalError(Exception):
    """A C status with its field, reason, position and optional numeric details."""

    def __init__(self, status: int, detail: ct.Structure) -> None:
        """Copy the details so no exception borrows mutable C storage."""
        self.status: int = status
        self.kind: ErrorKind | int = ErrorKind(status & 255) if status & 255 <= 5 else status & 255
        self.kind_name: str = LIB.rm_dimensional_error_kind_name(status).decode()
        self.name: str = detail.field.decode()
        self.reason: str = detail.reason.decode()
        self.position: int | None = (status >> 8) - 1 if status >= 256 else None
        if detail.set & 1:
            self.expected: int = detail.expected
        if detail.set & 2:
            self.found: int = detail.found
        if detail.set & 4:
            self.index: int = detail.index
        if detail.set & 8:
            self.expected_value: float = detail.expected_value
        if detail.set & 16:
            self.found_value: float = detail.found_value
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(DimensionalError, ValueError):
    """The input is outside the function's domain."""


class NoValueError(DimensionalError, ArithmeticError):
    """The function has no value for this input."""


class NullPointerError(DimensionalError):
    """A required pointer argument was null."""


class PanicError(DimensionalError):
    """The C library caught a panic."""


class UnknownError(DimensionalError):
    """The C library returned a status it does not name."""


_CLASSES: dict[ErrorKind, type[DimensionalError]] = {
    ErrorKind.OK: DimensionalError,
    ErrorKind.INVALID_INPUT: InvalidInputError,
    ErrorKind.NO_VALUE: NoValueError,
    ErrorKind.NULL_POINTER: NullPointerError,
    ErrorKind.PANIC: PanicError,
    ErrorKind.UNKNOWN_ERROR: UnknownError,
}
ERRORS: dict[str, type] = {cls.__name__: cls for cls in _CLASSES.values()} | {
    "ErrorKind": ErrorKind,
}


def check(code: int, detail: ct.Structure) -> None:
    """Raise the exception corresponding to this call's status and detail."""
    if code:
        raise _CLASSES[ErrorKind(min(code & 255, 5))](code, detail)
