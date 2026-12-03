"""Dimensionless numbers and catalog entries through the native C library."""

from . import _errors, _functions, _native
from ._functions import __all__ as __all__

globals().update(_errors.ERRORS)
globals().update(
    {name: getattr(_functions, name) for name in __all__ if name in _functions.FUNCTIONS}
)
LibraryNotFoundError = _native.LibraryNotFoundError
Factor, Number = _functions.Factor, _functions.Number
__version__ = _native.LIB.rm_dimensional_version().decode()
