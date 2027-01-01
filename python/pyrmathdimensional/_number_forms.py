"""The number forms: `name_ratio`, `name_i64` and the choice that `name` makes by argument type."""

import ctypes as ct
import functools
import sys
from collections.abc import Callable, Sequence
from fractions import Fraction
from inspect import Parameter, Signature
from typing import Any

from ._errors import check
from ._forms import FORMS
from ._native import LIB, TYPES

LIMIT = 2**63


def _pair(value: object) -> tuple[int, int]:
    """Return numerator and denominator of an int, a Fraction or an (int, int) pair."""
    if isinstance(value, tuple) and len(value) == 2:
        num, den = value
    elif isinstance(value, Fraction):
        num, den = value.numerator, value.denominator
    elif isinstance(value, int) and not isinstance(value, bool):
        num, den = value, 1
    else:
        message = f"expected int, Fraction or (int, int), got {type(value).__name__}"
        raise TypeError(message)
    for part in (num, den):
        if isinstance(part, bool) or not isinstance(part, int):
            message = "numerator and denominator must be int"
            raise TypeError(message)
        if not -LIMIT <= part < LIMIT:
            message = "the value does not fit in a 64-bit ratio"
            raise OverflowError(message)
    return num, den


def _call(name: str, suffix: str, values: Sequence, *, whole: bool) -> Fraction | float:
    """Call the C function `rm_dimensional_<name>_<suffix>` with ratio or integer arguments."""
    _, ratio, _ = FORMS[name]
    native = getattr(LIB, f"rm_dimensional_{name}_{suffix}")
    output = TYPES["Rational"] if ratio == "exact" else ct.c_double
    arguments: list = []
    for value in values:
        if whole and (isinstance(value, bool) or not isinstance(value, int)):
            message = "an integer form takes int arguments"
            raise TypeError(message)
        num, den = _pair(value)
        if whole:
            arguments.append(ct.c_int64(num))
        else:
            arguments.append(TYPES["Rational"](num, den))
    result: Any = output()
    detail = TYPES["ErrorDetail"]()
    native.restype = ct.c_int32
    native.argtypes = [type(a) for a in arguments] + [
        ct.POINTER(output),
        ct.POINTER(type(detail)),
    ]
    check(native(*arguments, ct.byref(result), ct.byref(detail)), detail)
    return Fraction(result.num, result.den) if ratio == "exact" else result.value


def _form(name: str, suffix: str) -> Callable:
    """Build `name_ratio` or `name_i64`."""
    params, ratio, _ = FORMS[name]
    kind = int if suffix == "i64" else int | Fraction | tuple[int, int]
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=kind) for p in params],
        return_annotation=Fraction if ratio == "exact" else float,
    )

    def call(*args: object, **kwargs: object) -> Fraction | float:
        bound = signature.bind(*args, **kwargs)
        return _call(name, suffix, list(bound.arguments.values()), whole=suffix == "i64")

    for key, value in {
        "__name__": f"{name}_{suffix}",
        "__qualname__": f"{name}_{suffix}",
        "__doc__": f"The `{suffix}` number form of `{name}`; see the Number types page.",
        "__signature__": signature,
        "__annotations__": dict.fromkeys(params, kind) | {"return": signature.return_annotation},
    }.items():
        setattr(call, key, value)
    return call


def forms() -> dict[str, Callable]:
    """Return every `name_ratio` and `name_i64` function that the list has."""
    out = {}
    for name, (_, ratio, integer) in FORMS.items():
        if ratio != "-":
            out[f"{name}_ratio"] = _form(name, "ratio")
        if integer:
            out[f"{name}_i64"] = _form(name, "i64")
    return out


def _checked_float(value: object) -> object:
    """Return an int or Fraction as a float; an int that a float cannot hold is an error."""
    if isinstance(value, int):
        converted = float(value)
        if int(converted) != value:
            message = f"the integer {value} is not exactly a float; use a ratio form"
            raise ValueError(message)
        return converted
    if isinstance(value, Fraction):
        return float(value)
    return value


def _is_number(value: object) -> bool:
    """Return True for an int or Fraction that is not a bool."""
    return isinstance(value, int | Fraction) and not isinstance(value, bool)


def dispatch(
    name: str, plain: Callable, single: Callable | None, ratio: Callable | None
) -> Callable:
    """Return `name`: it picks the form from the types of the real arguments."""
    params = FORMS[name][0]

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        if kwargs:
            if len(args) + len(kwargs) != len(params) or set(kwargs) - set(params[len(args) :]):
                return plain(*args, **kwargs)
            args = (*args, *(kwargs[p] for p in params[len(args) :]))
        if any(isinstance(a, bool) for a in args):
            message = f"{name}: a bool is not a number here"
            raise TypeError(message)
        if len(args) != len(params) or all(type(a) is float for a in args):
            return plain(*args)
        numpy = sys.modules.get("numpy")
        if (
            numpy is not None
            and single is not None
            and all(isinstance(a, numpy.float32) for a in args)
        ):
            return numpy.float32(single(*(float(a) for a in args)))  # type: ignore[arg-type]
        reals = all(_is_number(a) or type(a) is float for a in args)
        if not reals or not any(_is_number(a) for a in args):
            return plain(*args)
        if ratio is not None and all(_is_number(a) for a in args):
            return ratio(*args)
        return plain(*(_checked_float(a) for a in args))

    call.__annotations__ = dict(getattr(plain, "__annotations__", {}))
    return call


def install(names: dict[str, object]) -> None:
    """Replace each name of the list in `names` by its type-choosing form."""
    for name, (_, ratio, _) in FORMS.items():
        single = names.get(f"{name}_f32")
        if callable(single):
            names[f"{name}_f32"] = dispatch(name, single, None, None)
        if name in names and callable(names[name]):
            names[name] = dispatch(
                name,
                names[name],  # type: ignore[arg-type]
                names.get(f"{name}_f32"),  # type: ignore[arg-type]
                names.get(f"{name}_ratio") if ratio != "-" else None,  # type: ignore[arg-type]
            )
