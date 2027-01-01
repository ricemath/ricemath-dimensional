"""Generate the public functions from the ABI parameter table."""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from fractions import Fraction
from inspect import Parameter, Signature
from operator import attrgetter

<<<<<<< HEAD
from . import _batches, _uncertain
=======
from . import _number_forms, _uncertain
>>>>>>> d507ab2983023186025738d7f584478f4cdb99f7
from ._errors import ERRORS, check
from ._native import LIB, PROTOTYPES, SCALARS, TYPES, LibraryNotFoundError, ctype

Native = ct.Array | ct.Structure | ct.c_int64 | ct.c_size_t | ct.c_float | ct.c_double | ct.c_char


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


def factory(name: str, parameters: str) -> Callable:
    """Build a checked wrapper with the C order and a Python signature."""
    result_type = ({"catalog": tuple[Number, ...], "find": Number} | _RETURNS).get(name, float)
    annotations: dict[str, object] = dict.fromkeys(
        [
            "vars",
            "exponents",
            "d",
            "group",
            "values",
            "model",
            "prototype",
            "order",
            "repeating",
        ],
        Sequence,
    )
    annotations.update(symbol=str, index=int, text=str, out=int, buf=int, unknown=int)
    params = {
        (p + "_" if p in {"lambda", "vars"} else p): annotations.get(p, float)
        for p in parameters.split()
    }
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=t) for p, t in params.items()],
        return_annotation=result_type,
    )
    output = TYPES["Number"] if name in {"find", "entry"} else ct.c_double
    output = ct.c_float if name.endswith("_f32") else output

    def call(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        if name in _RETURNS:
            return _batch(name, list(bound.arguments.values()))
        detail = TYPES["ErrorDetail"]()
        if name == "catalog":
            return tuple(_ENTRY(i) for i in range(LIB.rm_dimensional_catalog_len()))
        native = getattr(LIB, "rm_dimensional_" + ("catalog" if name == "entry" else name))
        result = output()
        values = list(bound.arguments.values())
        if name == "find":
            text = values[0].encode("utf-8")
            values = [ct.c_char_p(text), len(text)]
        try:
            code = native(*values, ct.byref(result), ct.byref(detail))
        except ct.ArgumentError:
            if name.removesuffix("_f32") in SCALARS and any(map(_uncertain.is_measured, values)):
                return _uncertain.propagate(name, list(params), values)
            raise
        check(code, detail)
        if not isinstance(result, ct.Structure):
            return result.value
        return Number(
            *(getattr(result, n).decode() for n in ("symbol", "name", "function", "definition")),
            denominator=result.denominator,
            factors=tuple(
                Factor(tuple(f.dimension.exponents), f.exponent, f.name.decode())
                for f in result.factors[: result.factor_count]
            ),
        )

<<<<<<< HEAD
    call.__name__, call.__doc__ = name, f"Call {name} through C; out and buf give capacity."
    # inspect.signature reads this protocol attribute for generated wrappers.
    call.__dict__["__signature__"] = signature
=======
    call.__name__, call.__doc__ = (
        name,
        f"Call {name} through C; out and buf give capacity.",
    )
    call.__signature__ = signature
>>>>>>> d507ab2983023186025738d7f584478f4cdb99f7
    call.__annotations__ = params | {"return": result_type}
    return call


# Extend the loader's tables with the remaining scalar and pi exports.
_EXTRA = """jakob cp dt h_fg;stefan cp dt l_f;graetz v d x alpha;boiling q mass_flux h_fg
damkohler k l v;thiele_modulus l k d;mass_stanton hm v;mass_biot hm l d"""


def rows(text: str) -> dict[str, str]:
    """Decode the shared semicolon-separated name and parameter rows."""
    return dict(row.split(" ", 1) for row in text.replace("\n", ";").split(";"))


extra = rows(_EXTRA)
SCALARS.update(extra)
_exact_rows = """rank vars;product_dimension vars exponents;format_dimension d buf
parse_dimension text;nullspace_basis vars out;default_repeating vars out
repeating_by_preference vars order out;is_repeating_set vars repeating
pi_groups vars repeating out;pi_value group values;prototype_value group model prototype unknown"""
_EXACT = rows(_exact_rows)
_EXACT.update({name + "_f32": _EXACT[name] for name in ("pi_value", "prototype_value")})
_RETURNS: dict[str, object] = {
    name: float if name.startswith(("pi_value", "prototype_value")) else tuple for name in _EXACT
}
_RETURNS.update(rank=int, format_dimension=str, is_repeating_set=bool)
_layouts = {name: "f64 " * len(params.split()) + "f64*" for name, params in extra.items()}
_layouts.update(
    repeating_by_preference="Dimension* size size* size size* size size*",
    is_repeating_set="Dimension* size size* size size*",
    pi_value="Rational* size f64* size f64*",
    prototype_value="Rational* size f64* size f64* size size f64*",
)
TYPES["f32"] = ct.c_float
for _name, _layout in _layouts.items():
    for _suffix in ("", "_f32") if "f64" in _layout else ("",):
        _kinds = _layout.replace("f64", "f32" if _suffix else "f64") + " ErrorDetail*"
        _native = getattr(LIB, "rm_dimensional_" + _name + _suffix)
        PROTOTYPES[_name + _suffix] = (ct.c_int32, [ctype(k) for k in _kinds.split()])
        for _attribute, _value in (
            ("restype", ct.c_int32),
            ("argtypes", PROTOTYPES[_name + _suffix][1]),
        ):
            setattr(_native, _attribute, _value)


def array(kind: type[Native], values: Sequence = (), capacity: int = 0) -> ct.Array:
    """Keep a non-null buffer and reject negative capacity."""
    if capacity < 0:
        message = "capacity must not be negative"
        raise ValueError(message)
    return (kind * max(1, len(values), capacity))(*values)


def exact_arguments(name: str, values: list, count: ct.c_size_t) -> tuple[list, Native]:
    """Convert slices, scalars and capacities into C argument order."""
    if name.startswith(("pi_value", "prototype_value")):
        group, *rest = values
        fractions = [TYPES["Rational"](x.numerator, x.denominator) for x in map(Fraction, group)]
        args = [array(TYPES["Rational"], fractions), len(group)]
        kind = ct.c_float if name.endswith("_f32") else ct.c_double
        for vector in rest[: 1 if name.startswith("pi_value") else 2]:
            args.extend((array(kind, vector), len(vector)))
        if name.startswith("prototype_value"):
            args.append(rest[-1])
        result: Native = kind()
    elif name == "parse_dimension":
        text = values[0].encode("utf-8")
        args, result = [ct.c_char_p(text), len(text)], TYPES["Dimension"]()
    elif name == "format_dimension":
        d, capacity = values
        result = array(ct.c_char, capacity=capacity)
        dimension = TYPES["Dimension"]((ct.c_int32 * 7)(*d))
        args = [ct.byref(dimension), result, capacity, ct.byref(count)]
    else:
        variables, *rest = values
        dims = [TYPES["Dimension"]((ct.c_int32 * 7)(*d)) for d in variables]
        args = [array(TYPES["Dimension"], dims), len(dims)]
        result = count
        if name == "product_dimension":
            args.extend((array(ct.c_int64, rest[0]), len(rest[0])))
            result = TYPES["Dimension"]()
        elif name in {"pi_groups", "repeating_by_preference", "is_repeating_set"}:
            args.extend((array(ct.c_size_t, rest[0]), len(rest[0])))
        if name in {
            "pi_groups",
            "nullspace_basis",
            "default_repeating",
            "repeating_by_preference",
        }:
            capacity = rest[-1]
            kind = {
                "pi_groups": TYPES["Rational"] * 16,
                "nullspace_basis": ct.c_int64 * 16,
            }.get(name, ct.c_size_t)
            result = array(kind, capacity=capacity)
            args.extend((result, capacity, ct.byref(count)))
    if not isinstance(result, ct.Array):
        args.append(ct.byref(result))
    return args, result


def _batch(name: str, values: list) -> object:
    """Call the exact path; an uncertain array element is a clear TypeError."""
    try:
        return exact(name, values)
    except (TypeError, ct.ArgumentError):
        for value in values:
            if isinstance(value, Sequence):
                _uncertain.reject_batch(name, value)
        raise


def exact(name: str, values: list) -> object:
    """Call C and return an independent immutable result."""
    detail, count = TYPES["ErrorDetail"](), ct.c_size_t()
    args, result = exact_arguments(name, values, count)
    check(getattr(LIB, "rm_dimensional_" + name)(*args, ct.byref(detail)), detail)
    width = len(values[0])
    if name == "format_dimension" and isinstance(result, ct.Array):
        return bytes(result[: count.value]).decode("utf-8")
    if isinstance(result, ct.Structure):
        return tuple(attrgetter("exponents")(result))
    if isinstance(result, ct.Array):
        rows = result[: count.value]
        if name == "pi_groups":
            return tuple(tuple(Fraction(x.num, x.den) for x in row[:width]) for row in rows)
        if name == "nullspace_basis":
            return tuple(tuple(row[:width]) for row in rows)
        return tuple(rows)
    return bool(result.value) if name == "is_repeating_set" else result.value


_selected = list(SCALARS)
FUNCTIONS = {name + suffix: SCALARS[name] for name in _selected for suffix in ("", "_f32")}
FUNCTIONS.update(_EXACT, catalog="", find="symbol")
_UNCERTAIN_NAMES = (
    "NearLimitWarning",
    "BindingError",
    "BadStdDevError",
    "BadCorrelationError",
    "UnavailableOutputError",
    "UncertainResult",
)
UNCERTAIN_SCALARS = frozenset(FUNCTIONS) - frozenset(_EXACT) - {"catalog", "find"}
__all__: list[str]
_public_types = (Factor, LibraryNotFoundError, Number)
globals().update(
    ERRORS
    | {n: getattr(_uncertain, n) for n in _UNCERTAIN_NAMES}
    | {name: factory(name, params) for name, params in FUNCTIONS.items()}
<<<<<<< HEAD
    | _batches.FUNCTIONS,
    __all__=[
        *FUNCTIONS,
        *_batches.FUNCTIONS,
=======
    | _number_forms.forms(),
    __all__=[
        *FUNCTIONS,
        *_number_forms.forms(),
>>>>>>> d507ab2983023186025738d7f584478f4cdb99f7
        *ERRORS,
        *_UNCERTAIN_NAMES,
        *(t.__name__ for t in _public_types),
        "__version__",
    ],
)
_ENTRY = factory("entry", "index")
__version__ = LIB.rm_dimensional_version().decode()
