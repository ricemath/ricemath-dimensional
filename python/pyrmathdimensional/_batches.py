"""One C call per table, with caller-visible row errors and owned double arrays."""

from __future__ import annotations

import array
import ctypes as ct
import inspect
import sys
from typing import TYPE_CHECKING, cast

from ._errors import DimensionalError, check
from ._native import LIB, PROTOTYPES, TYPES, ctype

if TYPE_CHECKING:
    from collections.abc import Callable


def _column(value: object) -> array.array[float]:
    """Copy a double buffer into aligned, owned storage, including read-only buffers."""
    # Python 3.11 has no public buffer protocol type; memoryview validates the object.
    view = memoryview(cast("bytes", value))
    if view.ndim != 1:
        message = "batch inputs must be one-dimensional double buffers"
        raise ValueError(message)
    if view.format in {"B", "b", "c"}:
        view = memoryview(view.tobytes()).cast("d")
    native = "<d" if sys.byteorder == "little" else ">d"
    if view.format not in {"d", "@d", "=d", native} or view.itemsize != ct.sizeof(ct.c_double):
        message = "batch inputs must contain native doubles"
        raise TypeError(message)
    return array.array("d", memoryview(view.tobytes()).cast("d").tolist())


def _call(
    name: str, values: tuple[object, ...]
) -> tuple[array.array[float], tuple[int, DimensionalError] | None]:
    """Keep buffers alive for one C call and return the first element error as data."""
    columns = [_column(value) for value in values]
    result = array.array("d", [0.0]) * len(columns[0])
    owned = [*columns, result]
    pointers = [
        (ct.c_double * len(column)).from_buffer(column) if column else (ct.c_double * 1)()
        for column in owned
    ]
    arguments: list[object] = []
    for pointer, column in zip(pointers, owned, strict=True):
        arguments.extend((pointer, len(column)))
    index = ct.c_size_t()
    detail = TYPES["ErrorDetail"]()
    code = getattr(LIB, "rm_dimensional_" + name)(*arguments, ct.byref(index), ct.byref(detail))
    try:
        check(code, detail)
    except DimensionalError as error:
        if any(len(column) != len(result) for column in columns):
            raise
        return result, (index.value, error)
    return result, None


def reynolds_batch(
    rho: object, v: object, length: object, mu: object
) -> tuple[array.array[float], tuple[int, DimensionalError] | None]:
    """Apply Reynolds to double buffers; return (values, first_failure)."""
    return _call("reynolds_batch", (rho, v, length, mu))


def mach_batch(
    v: object, c: object
) -> tuple[array.array[float], tuple[int, DimensionalError] | None]:
    """Apply Mach to double buffers; return (values, first_failure)."""
    return _call("mach_batch", (v, c))


def prandtl_batch(
    cp: object, mu: object, k: object
) -> tuple[array.array[float], tuple[int, DimensionalError] | None]:
    """Apply Prandtl to double buffers; return (values, first_failure)."""
    return _call("prandtl_batch", (cp, mu, k))


def nusselt_batch(
    h: object, length: object, k: object
) -> tuple[array.array[float], tuple[int, DimensionalError] | None]:
    """Apply Nusselt to double buffers; return (values, first_failure)."""
    return _call("nusselt_batch", (h, length, k))


FUNCTIONS: dict[str, Callable] = {
    function.__name__: function
    for function in (reynolds_batch, mach_batch, prandtl_batch, nusselt_batch)
}
for _name, _function in FUNCTIONS.items():
    _count = len(inspect.signature(_function).parameters)
    _layout = "f64* size " * (_count + 1) + "size* ErrorDetail*"
    _prototype = (ct.c_int32, [ctype(kind) for kind in _layout.split()])
    PROTOTYPES[_name] = _prototype
    _native = getattr(LIB, "rm_dimensional_" + _name)
    _native.restype, _native.argtypes = _prototype
