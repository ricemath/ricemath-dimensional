"""Dimensionless numbers and catalog entries through the native C library."""

from . import _errors, _functions, _native

__all__ = list(
    (
        "DimensionalError",
        "InvalidInputError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
        "ErrorKind",
        "LibraryNotFoundError",
        "Factor",
        "Number",
        "__version__",
        *_functions.FUNCTIONS,
    )
)
globals().update({name: getattr(_errors, name) for name in __all__[:7]})
globals().update({name: getattr(_functions, name) for name in _functions.FUNCTIONS})
LibraryNotFoundError = _native.LibraryNotFoundError
Factor, Number = _functions.Factor, _functions.Number
__version__ = _native.LIB.rm_dimensional_version().decode()
