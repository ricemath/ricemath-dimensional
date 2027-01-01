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

from . import _functions, _number_forms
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

    def translated_error(error: _CtypesError) -> Exception:
        """Copy a scalar or returned batch error into the active backend's class."""
        raised = getattr(native, type(error).__name__)(str(error))
        for attribute in _ATTRIBUTES.split():
            if hasattr(error, attribute):
                setattr(raised, attribute, getattr(error, attribute))
        return raised

    @functools.wraps(function)
    def call(*args: object, **kwargs: object) -> object:
        try:
            result = function(*args, **kwargs)
            if function.__name__.endswith("_batch") and result[1] is not None:
                values, (index, error) = result
                return values, (index, translated_error(error))
        except _CtypesError as error:
            raise translated_error(error) from None
        else:
            return result

    return call


def _public(native: ModuleType | None) -> dict[str, object]:
    """Give every public name: the pyo3 object if the module has it, else the ctypes object."""
    names = {name: getattr(_functions, name) for name in __all__}
    if native is None:
        _number_forms.install(names)
        return names
    for name, value in names.items():
        if hasattr(native, name):
            names[name] = getattr(native, name)
        elif callable(value) and not isinstance(value, type):
            names[name] = _translated(value, native)
    _number_forms.install(names)
    return names


BACKEND = "ctypes" if _pyo3 is None else "pyo3"
globals().update(_public(_pyo3))
