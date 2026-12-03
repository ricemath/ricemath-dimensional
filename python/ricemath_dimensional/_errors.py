"""Translate caller-owned C details into typed Python exceptions."""

import ctypes as ct
from enum import IntEnum

from ._native import LIB

_kinds = "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR"
ErrorKind = IntEnum("ErrorKind", _kinds, start=0)


class DimensionalError(Exception):
    """A C status with its field, reason, position and optional numeric details."""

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


def _exception(name: str, base: type[Exception] = Exception) -> type[DimensionalError]:
    """Declare a named native failure with its standard Python exception base."""
    return type(name, (DimensionalError, base), {"__doc__": f"Native {name} failure."})


InvalidInputError = _exception("InvalidInputError", ValueError)
NoValueError = _exception("NoValueError", ArithmeticError)
NullPointerError = _exception("NullPointerError")
PanicError = _exception("PanicError")
UnknownError = _exception("UnknownError")
_CLASSES = (
    DimensionalError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
ERRORS = {cls.__name__: cls for cls in _CLASSES} | {"ErrorKind": ErrorKind}


def check(code: int, detail: ct.Structure) -> None:
    """Raise the exception corresponding to this call's status and detail."""
    if code:
        raise _CLASSES[min(code & 255, 5)](code, detail)
