"""Load the C ABI and declare its complete ordered prototype table."""

import ctypes as ct
import os
import sys
from pathlib import Path

class Dimension(ct.Structure):
    """Seven SI base exponents."""
    _fields_ = [("exponents", ct.c_int32 * 7)]


class Rational(ct.Structure):
    """A numerator and denominator."""
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


class Echelon(ct.Structure):
    """A reduced dimension matrix."""
    _fields_ = [("entries", Rational * 16 * 7), ("pivots", ct.c_int32 * 7),
                ("rank", ct.c_int32), ("variables", ct.c_int32)]


class Factor(ct.Structure):
    """A named dimensional factor."""
    _fields_ = [("dimension", Dimension), ("exponent", ct.c_int32), ("name", ct.c_char * 8)]


class Number(ct.Structure):
    """A catalog entry."""
    _fields_ = [("symbol", ct.c_char * 8), ("name", ct.c_char * 32),
                ("function", ct.c_char * 16), ("definition", ct.c_char * 32),
                ("denominator", ct.c_int32), ("factor_count", ct.c_int32), ("factors", Factor * 6)]


class ErrorDetail(ct.Structure):
    """Caller-owned error data."""
    _fields_ = [("code", ct.c_int32), ("set", ct.c_uint32), ("expected", ct.c_uint64),
                ("found", ct.c_uint64), ("index", ct.c_uint64), ("expected_value", ct.c_double),
                ("found_value", ct.c_double), ("field", ct.c_char * 32), ("reason", ct.c_char * 128)]


SCALARS = {
    "reynolds": "rho v l mu",
    "reynolds_kinematic": "v l nu",
    "mach": "v c",
    "froude": "v g l",
    "euler": "dp rho v",
    "strouhal": "f l v",
    "knudsen": "lambda l",
    "weber": "rho v l sigma",
    "capillary": "mu v sigma",
    "bond": "drho g l sigma",
    "prandtl": "cp mu k",
    "nusselt": "h l k",
    "biot": "h l k",
    "peclet": "v l alpha",
    "stanton": "h rho v cp",
    "fourier": "alpha t l",
    "schmidt": "nu d",
    "sherwood": "hm l d",
    "lewis": "alpha d",
    "mass_peclet": "v l d",
    "grashof": "g beta dt l nu",
    "rayleigh": "g beta dt l nu alpha",
    "richardson": "g beta dt l v",
    "eckert": "v cp dt",
    "archimedes": "rho drho g l mu",
    "galilei": "g l nu",
    "morton": "g mu drho rho sigma",
    "ohnesorge": "mu rho sigma l",
    "dean": "rho v d mu dc",
    "rossby": "v f l",
    "ekman": "nu f l",
    "cauchy": "rho v k_bulk",
    "stokes_number": "tau v l",
    "hartmann": "b l sigma_e mu",
}
PROTOTYPES = {}
for _name, _params in list(SCALARS.items())[:24]:
    for _suffix, _float in (("", ct.c_double), ("_f32", ct.c_float)):
        PROTOTYPES[_name + _suffix] = (ct.c_int32, [_float] * len(_params.split()) + [ct.POINTER(_float), ct.POINTER(ErrorDetail)])
PROTOTYPES.update({
    "echelon_form": (ct.c_int32, [ct.POINTER(Dimension), ct.c_size_t, ct.POINTER(Echelon), ct.POINTER(ErrorDetail)]),
    "rank": (ct.c_int32, [ct.POINTER(Dimension), ct.c_size_t, ct.POINTER(ct.c_size_t), ct.POINTER(ErrorDetail)]),
    "product_dimension": (ct.c_int32, [ct.POINTER(Dimension), ct.c_size_t, ct.POINTER(ct.c_int64), ct.c_size_t, ct.POINTER(Dimension), ct.POINTER(ErrorDetail)]),
    "nullspace_basis": (ct.c_int32, [ct.POINTER(Dimension), ct.c_size_t, ct.POINTER(ct.c_int64 * 16), ct.c_size_t, ct.POINTER(ct.c_size_t), ct.POINTER(ErrorDetail)]),
    "default_repeating": (ct.c_int32, [ct.POINTER(Dimension), ct.c_size_t, ct.POINTER(ct.c_size_t), ct.c_size_t, ct.POINTER(ct.c_size_t), ct.POINTER(ErrorDetail)]),
    "pi_groups": (ct.c_int32, [ct.POINTER(Dimension), ct.c_size_t, ct.POINTER(ct.c_size_t), ct.c_size_t, ct.POINTER(Rational * 16), ct.c_size_t, ct.POINTER(ct.c_size_t), ct.POINTER(ErrorDetail)]),
    "dimension_product": (ct.c_int32, [ct.POINTER(Dimension), ct.POINTER(Dimension), ct.POINTER(Dimension), ct.POINTER(ErrorDetail)]),
    "dimension_quotient": (ct.c_int32, [ct.POINTER(Dimension), ct.POINTER(Dimension), ct.POINTER(Dimension), ct.POINTER(ErrorDetail)]),
    "dimension_power": (ct.c_int32, [ct.POINTER(Dimension), ct.c_int32, ct.POINTER(Dimension), ct.POINTER(ErrorDetail)]),
    "rational_new": (ct.c_int32, [ct.c_int64, ct.c_int64, ct.POINTER(Rational), ct.POINTER(ErrorDetail)]),
    "rational_checked_add": (ct.c_int32, [ct.POINTER(Rational), ct.POINTER(Rational), ct.POINTER(Rational), ct.POINTER(ErrorDetail)]),
    "rational_checked_sub": (ct.c_int32, [ct.POINTER(Rational), ct.POINTER(Rational), ct.POINTER(Rational), ct.POINTER(ErrorDetail)]),
    "rational_checked_mul": (ct.c_int32, [ct.POINTER(Rational), ct.POINTER(Rational), ct.POINTER(Rational), ct.POINTER(ErrorDetail)]),
    "rational_checked_div": (ct.c_int32, [ct.POINTER(Rational), ct.POINTER(Rational), ct.POINTER(Rational), ct.POINTER(ErrorDetail)]),
    "rational_checked_neg": (ct.c_int32, [ct.POINTER(Rational), ct.POINTER(Rational), ct.POINTER(ErrorDetail)]),
    "format_dimension": (ct.c_int32, [ct.POINTER(Dimension), ct.POINTER(ct.c_char), ct.c_size_t, ct.POINTER(ct.c_size_t), ct.POINTER(ErrorDetail)]),
    "parse_dimension": (ct.c_int32, [ct.c_char_p, ct.c_size_t, ct.POINTER(Dimension), ct.POINTER(ErrorDetail)]),
    "find": (ct.c_int32, [ct.c_char_p, ct.c_size_t, ct.POINTER(Number), ct.POINTER(ErrorDetail)]),
    "catalog": (ct.c_int32, [ct.c_size_t, ct.POINTER(Number), ct.POINTER(ErrorDetail)]),
})
for _name, _params in list(SCALARS.items())[24:]:
    for _suffix, _float in (("", ct.c_double), ("_f32", ct.c_float)):
        PROTOTYPES[_name + _suffix] = (ct.c_int32, [_float] * len(_params.split()) + [ct.POINTER(_float), ct.POINTER(ErrorDetail)])
PROTOTYPES.update(catalog_len=(ct.c_size_t, []), error_kind=(ct.c_int32, [ct.c_int32]),
                  error_kind_name=(ct.c_char_p, [ct.c_int32]), version=(ct.c_char_p, []))


class LibraryNotFoundError(OSError):
    """The configured or repository C library cannot be loaded."""


def load() -> ct.CDLL:
    """Load the override, or the platform library under the repository root."""
    filename = {"darwin": "libricemath_dimensional_capi.dylib", "win32": "ricemath_dimensional_capi.dll"}.get(sys.platform, "libricemath_dimensional_capi.so")
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_DIMENSIONAL_LIB")
    try:
        library = ct.CDLL(str(Path(override).resolve() if override else default))
    except OSError as error:
        message = f"C library unavailable: RICEMATH_DIMENSIONAL_LIB={override!r}; repository default={default}"
        raise LibraryNotFoundError(message) from error
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_dimensional_" + name)
        function.restype, function.argtypes = result, arguments
    return library


LIB = load()
