"""Dimensionless numbers and exact dimension analysis.

The package uses the compiled pyo3 module `pyrmathdimensional._native_pyo3` when it is present,
else the ctypes layer over the C library. A name that the pyo3 module does not have comes from
the ctypes layer; its errors are raised again as the pyo3 class of the same name, so one
`except DimensionalError` catches the errors of both layers.
"""

import functools
import importlib
from collections.abc import Callable
from types import ModuleType

from . import _functions
from ._errors import DimensionalError as _CtypesError
from ._functions import __all__ as __all__

_pyo3: ModuleType | None
try:
    _pyo3 = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    _pyo3 = None

_ATTRIBUTES = "status kind kind_name name reason position expected found index"
_ATTRIBUTES += " expected_value found_value"


def _translated(function: Callable, native: ModuleType) -> Callable:
    """Wrap a ctypes function so that its errors are raised as the pyo3 class of the same name."""

    @functools.wraps(function)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return function(*args, **kwargs)
        except _CtypesError as error:
            raised = getattr(native, type(error).__name__)(str(error))
            for attribute in _ATTRIBUTES.split():
                if hasattr(error, attribute):
                    setattr(raised, attribute, getattr(error, attribute))
            raise raised from None

    return call


def _measured_fallback(plain: Callable, uncertain: Callable) -> Callable:
    """Try the pyo3 function first; look at `nominal` only after it rejects a non-number."""

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except TypeError:
            if any(hasattr(v, "nominal") for v in (*args, *kwargs.values())):
                return uncertain(*args, **kwargs)
            raise

    return call


def _public(native: ModuleType | None) -> dict[str, object]:
    """Give every public name: the pyo3 object if the module has it, else the ctypes object."""
    names = {name: getattr(_functions, name) for name in __all__}
    if native is None:
        return names
    for name, value in names.items():
        if hasattr(native, name):
            names[name] = getattr(native, name)
            if name in _functions.UNCERTAIN_SCALARS:
                names[name] = _measured_fallback(names[name], value)
        elif callable(value) and not isinstance(value, type):
            names[name] = _translated(value, native)
    return names


BACKEND = "ctypes" if _pyo3 is None else "pyo3"
globals().update(_public(_pyo3))
