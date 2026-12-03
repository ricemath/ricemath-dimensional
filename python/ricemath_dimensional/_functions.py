"""Generate the part-one functions from the ABI parameter table."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from inspect import Parameter, Signature
from typing import TYPE_CHECKING

from ._errors import ERRORS, check
from ._native import LIB, SCALARS, TYPES, LibraryNotFoundError


@dataclass(frozen=True)
class Factor:
    """An immutable dimension, exponent and factor name."""

    dimension: tuple[int, ...]
    exponent: int
    name: str


@dataclass(frozen=True)
class Number:
    """An immutable named-number definition and its factors."""

    symbol: str
    name: str
    function: str
    definition: str
    denominator: int
    factors: tuple[Factor, ...]


def number(value: ct.Structure) -> Number:
    """Copy the C entry and its factors to immutable Python values."""
    return Number(
        **{n: getattr(value, n).decode() for n in ("symbol", "name", "function", "definition")},
        denominator=value.denominator,
        factors=tuple(
            Factor(tuple(f.dimension.exponents), f.exponent, f.name.decode())
            for f in value.factors[: value.factor_count]
        ),
    )


def factory(name: str, parameters: str) -> Callable:
    """Build a checked wrapper with the C order and a Python signature."""
    annotations = {"symbol": str, "index": int}
    result_type = {"catalog": tuple[Number, ...], "find": Number}.get(name, float)
    params = {p.replace("lambda", "lambda_"): annotations.get(p, float) for p in parameters.split()}
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=t) for p, t in params.items()],
        return_annotation=result_type,
    )
    output = TYPES["Number"] if name in {"find", "entry"} else ct.c_double
    if name.endswith("_f32"):
        output = ct.c_float

    def call(*args: float, **kwargs: float) -> float | Number | tuple[Number, ...]:
        bound = signature.bind(*args, **kwargs)
        detail = TYPES["ErrorDetail"]()
        if name == "catalog":
            return tuple(_ENTRY(i) for i in range(LIB.rm_dimensional_catalog_len()))
        native = getattr(LIB, "rm_dimensional_" + ("catalog" if name == "entry" else name))
        result = output()
        values = list(bound.arguments.values())
        if name == "find":
            text = values[0].encode("utf-8")
            values = [ct.c_char_p(text), len(text)]
        check(native(*values, ct.byref(result), ct.byref(detail)), detail)
        return number(result) if isinstance(result, ct.Structure) else result.value

    for attribute, value in {
        "__name__": name,
        "__doc__": f"Call {name} through C.",
        "__annotations__": params | {"return": result_type},
        "__signature__": signature,
    }.items():
        setattr(call, attribute, value)
    return call


_selected = list(SCALARS)[:10] + list(SCALARS)[20:]
FUNCTIONS = {name + suffix: SCALARS[name] for name in _selected for suffix in ("", "_f32")}
FUNCTIONS.update(catalog="", find="symbol")
globals().update(ERRORS)
globals().update({name: factory(name, params) for name, params in FUNCTIONS.items()})

_ENTRY = factory("entry", "index")

__version__ = LIB.rm_dimensional_version().decode()

if TYPE_CHECKING:
    __all__: list[str]
else:
    __all__ = (
        list(FUNCTIONS) + list(ERRORS) + ["Factor", "LibraryNotFoundError", "Number", "__version__"]
    )
