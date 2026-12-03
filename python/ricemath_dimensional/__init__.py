"""Dimensionless numbers and catalog entries through the native C library."""

from typing import TYPE_CHECKING

from . import _errors, _functions, _native

if TYPE_CHECKING:
    __all__: list[str]
else:
    __all__ = [
        *_functions.FUNCTIONS,
        *_errors.ERRORS,
        "Factor",
        "LibraryNotFoundError",
        "Number",
        "__version__",
    ]
globals().update(_errors.ERRORS)
globals().update({name: getattr(_functions, name) for name in _functions.FUNCTIONS})
LibraryNotFoundError = _native.LibraryNotFoundError
Factor, Number = _functions.Factor, _functions.Number
__version__ = _native.LIB.rm_dimensional_version().decode()
