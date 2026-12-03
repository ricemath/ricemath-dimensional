"""Dimensionless numbers and catalog entries through the native C library."""

from . import _errors, _functions, _native

__all__ = list(_functions.FUNCTIONS)
__all__ += list(_errors.ERRORS)
__all__ += ["Factor", "LibraryNotFoundError", "Number", "__version__"]
globals().update(_errors.ERRORS)
globals().update({name: getattr(_functions, name) for name in _functions.FUNCTIONS})
LibraryNotFoundError = _native.LibraryNotFoundError
Factor, Number = _functions.Factor, _functions.Number
__version__ = _native.LIB.rm_dimensional_version().decode()
