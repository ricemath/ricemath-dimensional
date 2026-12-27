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

    status: int
    kind: ErrorKind | int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float

    def __init__(self, status: int, detail: ct.Structure) -> None:
        """Copy the details so no exception borrows mutable C storage."""
        self.status = status
        self.kind = ErrorKind(status & 255) if status & 255 <= 5 else status & 255
        self.kind_name = LIB.rm_dimensional_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        fields = "expected found index expected_value found_value"
        for bit, field in enumerate(fields.split()):
            if detail.set & (1 << bit):
                setattr(self, field, getattr(detail, field))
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
ERRORS: dict[str, type] = {cls.__name__: cls for cls in _CLASSES.values()} | {"ErrorKind": ErrorKind}


def check(code: int, detail: ct.Structure) -> None:
    """Raise the exception corresponding to this call's status and detail."""
    if code:
        raise _CLASSES[ErrorKind(min(code & 255, 5))](code, detail)
