"""Propagate measured inputs through the C _propagate functions.

Only used after the plain call rejected a non-number. A measured input is any object with
`nominal` and `std_dev` attributes; no uncertainty package is imported.
"""

import ctypes as ct
import math
import warnings
from collections.abc import Callable, Sequence
from dataclasses import dataclass, field
from itertools import chain
from typing import Any

from ._errors import DimensionalError, check
from ._native import LIB, TYPES

NOTE_NEAR_LIMIT, NOTE_UNAVAILABLE = 1, 2
BAD_STD_DEV, BAD_CORRELATION, UNAVAILABLE = 6, 7, 8


class NearLimitWarning(UserWarning):
    """An input's two-standard-deviation interval leaves its range or meets a corner."""


class BindingError(DimensionalError):
    """Base of the named errors raised by the uncertain path."""


class BadStdDevError(BindingError, ValueError):
    """An input std_dev is negative, infinite or NaN."""


class BadCorrelationError(BindingError, ValueError):
    """The correlation matrix of the inputs is not valid."""


class UnavailableOutputError(BindingError, ArithmeticError):
    """The only output has no linear uncertainty, or no output remains."""


@dataclass(frozen=True)
class UncertainResult:
    """Output fields: None for an unavailable field, with its reason in `unavailable`."""

    value: object | None
    std_dev: float | None
    unavailable: dict[str, str] = field(default_factory=dict)

    def __str__(self) -> str:
        """Show each field, with the reason for an unavailable one."""
        parts = [f"value={self.value}", f"std_dev={self.std_dev}"]
        parts += [f"{name} unavailable: {why}" for name, why in self.unavailable.items()]
        return "UncertainResult(" + ", ".join(parts) + ")"


def is_measured(x: object) -> bool:
    """Tell whether x carries the `nominal` and `std_dev` attributes."""
    return hasattr(x, "nominal") and hasattr(x, "std_dev")


def has_measured(values: object) -> bool:
    """Tell whether a scalar or a nested sequence holds a measured number."""
    if is_measured(values):
        return True
    if isinstance(values, (str, bytes)) or not isinstance(values, Sequence):
        return False
    return any(has_measured(v) for v in values)


def reject_batch(name: str, values: Sequence) -> None:
    """Raise a clear TypeError when an array argument holds an uncertain element."""
    if any(has_measured(v) for v in values):
        message = f"{name}: uncertain array elements are not supported; pass plain numbers"
        raise TypeError(message)


def correlations(inputs: Sequence) -> ct.Array | None:
    """Build the row-major matrix from covariances; None when all inputs are independent."""
    n = len(inputs)
    matrix = [[0.0] * n for _ in range(n)]
    found = False
    for i, a in enumerate(inputs):
        matrix[i][i] = 1.0
        for j in range(i + 1, n):
            b = inputs[j]
            sa, sb = _std(a), _std(b)
            if sa > 0.0 and sb > 0.0 and is_measured(a) and is_measured(b):
                cov = (a is b and sa * sa) or _covariance(a, b)
                if cov:
                    matrix[i][j] = matrix[j][i] = cov / (sa * sb)
                    found = True
    return (ct.c_double * (n * n))(*chain.from_iterable(matrix)) if found else None


def _std(x: object) -> float:
    return float(getattr(x, "std_dev", 0.0)) if is_measured(x) else 0.0


def _covariance(a: object, b: object) -> float:
    covariance: Any = getattr(a, "covariance", None)
    return float(covariance(b)) if callable(covariance) else 0.0


def raise_status(code: int, detail: ct.Structure, names: Sequence[str]) -> None:
    """Raise the named binding error for a C status, naming the affected input."""
    kind = code & 255
    if kind in {BAD_STD_DEV, BAD_CORRELATION, UNAVAILABLE}:
        error = {BAD_STD_DEV: BadStdDevError, BAD_CORRELATION: BadCorrelationError}.get(
            kind, UnavailableOutputError
        )
        raised = error(code, detail)
        position = raised.position
        raised.input = names[position] if position is not None and position < len(names) else None
        raise raised
    check(code, detail)


def construct_result(outputs: dict[str, tuple[object, float] | str]) -> UncertainResult:
    """Make the result of named outputs: a pair is available, a string is the reason."""
    available = {k: v for k, v in outputs.items() if not isinstance(v, str)}
    reasons = {k: v for k, v in outputs.items() if isinstance(v, str)}
    if not available or (len(outputs) == 1 and reasons):
        name, reason = next(iter(reasons.items()), ("value", "no output remains"))
        message = f"unavailable: {name}: {reason}"
        raise UnavailableOutputError(UNAVAILABLE, _detail(name, reason)) from ValueError(message)
    value, std_dev = available.get("value", (None, None))
    return UncertainResult(value, std_dev, reasons)


def _detail(name: str, reason: str) -> ct.Structure:
    detail = TYPES["ErrorDetail"]()
    detail.field, detail.reason = name.encode()[:31], reason.encode()[:127]
    return detail


def propagate(name: str, parameter_names: Sequence[str], inputs: Sequence) -> object:
    """Evaluate `value + sum(g[i] * (x[i] - x[i].nominal))` with the caller's operators."""
    n = len(inputs)
    nominal = [float(x.nominal) if is_measured(x) else float(x) for x in inputs]
    deviation = [float(x.std_dev) if is_measured(x) else 0.0 for x in inputs]
    for i, s in enumerate(deviation):
        if not math.isfinite(s) or s < 0.0:
            detail = _detail("std_dev", f"std_dev of {parameter_names[i]} must be finite, not < 0")
            raise_status(BAD_STD_DEV + 256 * (i + 1), detail, parameter_names)
    native = getattr(LIB, f"rm_dimensional_{name.removesuffix('_f32')}_propagate")
    native.restype = ct.c_int32
    native.argtypes = [ct.POINTER(ct.c_double)] * 3 + [
        ct.POINTER(ct.c_double),
        ct.POINTER(ct.c_double),
        ct.POINTER(ct.c_int32),
        ct.POINTER(ct.c_double),
        ct.POINTER(TYPES["ErrorDetail"]),
    ]
    arrays = [(ct.c_double * n)(*v) for v in (nominal, deviation)]
    value, std_dev, note = ct.c_double(), ct.c_double(), ct.c_int32()
    gradient, detail = (ct.c_double * n)(), TYPES["ErrorDetail"]()
    code = native(
        *arrays,
        correlations(inputs),
        ct.byref(value),
        ct.byref(std_dev),
        ct.byref(note),
        gradient,
        ct.byref(detail),
    )
    raise_status(code, detail, parameter_names)
    kind, position = note.value % 256, note.value // 256 - 1
    if kind == NOTE_UNAVAILABLE:
        reason = "no linear uncertainty: the slope jumps or is undefined"
        construct_result({"value": reason})
    if kind == NOTE_NEAR_LIMIT:
        label = parameter_names[position] if 0 <= position < n else "input"
        warnings.warn(f"{name}: input {label} is near a limit or corner", NearLimitWarning, 3)
    nominal_value = _plain_nominal(name, nominal, value.value)
    measured = [(g, x) for g, x in zip(gradient, inputs, strict=True) if is_measured(x)]
    total = nominal_value + sum(g * (x - x.nominal) for g, x in measured)
    return construct_result({"value": (total, std_dev.value)}).value


def _plain_nominal(name: str, nominal: Sequence[float], from_c: float) -> float:
    """Use the plain float result of the twin (f32 rounds in its own width)."""
    if not name.endswith("_f32"):
        return from_c
    plain: Callable = getattr(LIB, f"rm_dimensional_{name}")
    out, detail = ct.c_float(), TYPES["ErrorDetail"]()
    check(plain(*nominal, ct.byref(out), ct.byref(detail)), detail)
    return out.value
