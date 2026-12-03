"""Generate the part-one functions from the ABI parameter table."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, SCALARS, TYPES

Factor = make_dataclass(
    "Factor", [("dimension", tuple[int, ...]), ("exponent", int), ("name", str)], frozen=True
)
Number = make_dataclass(
    "Number",
    [(name, str) for name in ("symbol", "name", "function", "definition")]
    + [("denominator", int), ("factors", tuple[Factor, ...])],
    frozen=True,
)


def number(value: ct.Structure) -> Number:
    """Copy the C entry and its factors to immutable Python values."""
    factors = tuple(
        Factor(tuple(f.dimension.exponents), f.exponent, f.name.decode())
        for f in value.factors[: value.factor_count]
    )
    return Number(
        *(getattr(value, n).decode() for n in ("symbol", "name", "function", "definition")),
        value.denominator,
        factors,
    )


def factory(name: str, parameters: str) -> Callable:
    """Build a checked wrapper with the C order and a Python signature."""
    signature = Signature(
        [
            Parameter(
                p.replace("lambda", "lambda_"), Parameter.POSITIONAL_OR_KEYWORD, annotation=float
            )
            for p in parameters.split()
        ],
        return_annotation=float,
    )

    def call(*args: float, **kwargs: float) -> float | Number | tuple[Number, ...]:
        bound = signature.bind(*args, **kwargs)
        detail = TYPES["ErrorDetail"]()
        if name == "catalog":
            return tuple(
                factory("entry", "index")(i) for i in range(LIB.rm_dimensional_catalog_len())
            )
        native = getattr(LIB, "rm_dimensional_" + ("catalog" if name == "entry" else name))
        result = (
            TYPES["Number"]()
            if name in {"find", "entry"}
            else (ct.c_float() if name.endswith("_f32") else ct.c_double())
        )
        values = list(bound.arguments.values())
        if name == "find":
            text = values[0].encode("utf-8")
            values = [ct.c_char_p(text), len(text)]
        check(native(*values, ct.byref(result), ct.byref(detail)), detail)
        return number(result) if name in {"find", "entry"} else result.value

    call.__name__, call.__doc__, call.__signature__ = (
        name,
        f"Call {name} through the C library.",
        signature,
    )
    call.__annotations__ = {
        p: parameter.annotation for p, parameter in signature.parameters.items()
    }
    call.__annotations__["return"] = signature.return_annotation
    return call


FUNCTIONS = {
    name + suffix: params
    for name, params in SCALARS.items()
    if name
    not in {
        "prandtl",
        "nusselt",
        "biot",
        "peclet",
        "stanton",
        "fourier",
        "schmidt",
        "sherwood",
        "lewis",
        "mass_peclet",
    }
    for suffix in ("", "_f32")
}
FUNCTIONS.update(catalog="", find="symbol")
globals().update({name: factory(name, params) for name, params in FUNCTIONS.items()})
