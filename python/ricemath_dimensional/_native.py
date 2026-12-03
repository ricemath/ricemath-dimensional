"""Load the C ABI and declare its complete ordered prototype table."""

import ctypes as ct
import os
import sys
from pathlib import Path

TYPES = {
    name: getattr(ct, "c_" + c)
    for name, c in (
        ("i32", "int32"),
        ("i64", "int64"),
        ("u32", "uint32"),
        ("u64", "uint64"),
        ("f64", "double"),
        ("size", "size_t"),
        ("char", "char"),
    )
}
LAYOUTS = """Dimension exponents:i32:7
Rational num:i64 den:i64
Echelon entries:Rational:16:7 pivots:i32:7 rank:i32 variables:i32
Factor dimension:Dimension exponent:i32 name:char:8
Number symbol:char:8 name:char:32 function:char:16 definition:char:32 denominator:i32
ErrorDetail code:i32 set:u32 expected:u64 found:u64 index:u64 expected_value:f64 found_value:f64
"""
# Complete the two long layouts before materializing the ABI structs.
LAYOUTS = LAYOUTS.replace("denominator:i32", "denominator:i32 factor_count:i32 factors:Factor:6")
LAYOUTS = LAYOUTS.replace("found_value:f64", "found_value:f64 field:char:32 reason:char:128")


def ctype(kind: str) -> type:
    """Resolve a scalar, array or pointer descriptor in the ABI table."""
    if kind.endswith("*"):
        return ct.POINTER(ctype(kind[:-1]))
    name, *dimensions = kind.split(":")
    value = TYPES[name]
    for length in dimensions:
        value *= int(length)
    return value


for _line in LAYOUTS.splitlines():
    _name, *_fields = _line.split()
    TYPES[_name] = type(
        _name,
        (ct.Structure,),
        {
            "_fields_": [
                (field.split(":", 1)[0], ctype(field.split(":", 1)[1])) for field in _fields
            ]
        },
    )
SCALARS = dict(
    line.split(" ", 1)
    for line in """reynolds rho v l mu
reynolds_kinematic v l nu
mach v c
froude v g l
euler dp rho v
strouhal f l v
knudsen lambda l
weber rho v l sigma
capillary mu v sigma
bond drho g l sigma
prandtl cp mu k
nusselt h l k
biot h l k
peclet v l alpha
stanton h rho v cp
fourier alpha t l
schmidt nu d
sherwood hm l d
lewis alpha d
mass_peclet v l d
grashof g beta dt l nu
rayleigh g beta dt l nu alpha
richardson g beta dt l v
eckert v cp dt
archimedes rho drho g l mu
galilei g l nu
morton g mu drho rho sigma
ohnesorge mu rho sigma l
dean rho v d mu dc
rossby v f l
ekman nu f l
cauchy rho v k_bulk
stokes_number tau v l
hartmann b l sigma_e mu""".splitlines()
)
PROTOTYPES = {}
for _index, (_name, _params) in enumerate(SCALARS.items()):
    if _index == 24:
        for _line in """echelon_form Dimension* size Echelon* ErrorDetail*
rank Dimension* size size* ErrorDetail*
product_dimension Dimension* size i64* size Dimension* ErrorDetail*
nullspace_basis Dimension* size i64:16* size size* ErrorDetail*
default_repeating Dimension* size size* size size* ErrorDetail*
pi_groups Dimension* size size* size Rational:16* size size* ErrorDetail*
dimension_product Dimension* Dimension* Dimension* ErrorDetail*
dimension_quotient Dimension* Dimension* Dimension* ErrorDetail*
dimension_power Dimension* i32 Dimension* ErrorDetail*
rational_new i64 i64 Rational* ErrorDetail*
rational_checked_add Rational* Rational* Rational* ErrorDetail*
rational_checked_sub Rational* Rational* Rational* ErrorDetail*
rational_checked_mul Rational* Rational* Rational* ErrorDetail*
rational_checked_div Rational* Rational* Rational* ErrorDetail*
rational_checked_neg Rational* Rational* ErrorDetail*
format_dimension Dimension* char* size size* ErrorDetail*
parse_dimension char* size Dimension* ErrorDetail*
find char* size Number* ErrorDetail*
catalog size Number* ErrorDetail*""".splitlines():
            _exact, *_kinds = _line.split()
            PROTOTYPES[_exact] = (ct.c_int32, [ctype(kind) for kind in _kinds])
    for _suffix, _float in (("", ct.c_double), ("_f32", ct.c_float)):
        PROTOTYPES[_name + _suffix] = (
            ct.c_int32,
            [_float] * len(_params.split()) + [ct.POINTER(_float), ctype("ErrorDetail*")],
        )
PROTOTYPES.update(
    catalog_len=(ct.c_size_t, []),
    error_kind=(ct.c_int32, [ct.c_int32]),
    error_kind_name=(ct.c_char_p, [ct.c_int32]),
    version=(ct.c_char_p, []),
)


class LibraryNotFoundError(OSError):
    """The configured or repository C library cannot be loaded."""


def load() -> ct.CDLL:
    """Load the override, or the platform library under the repository root."""
    filename = {
        "darwin": "libricemath_dimensional_capi.dylib",
        "win32": "ricemath_dimensional_capi.dll",
    }.get(sys.platform, "libricemath_dimensional_capi.so")
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_DIMENSIONAL_LIB")
    try:
        library = ct.CDLL(str(Path(override).resolve() if override else default))
    except OSError as error:
        message = (
            f"C library unavailable: RICEMATH_DIMENSIONAL_LIB={override!r}; "
            f"repository default={default}"
        )
        raise LibraryNotFoundError(message) from error
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_dimensional_" + name)
        function.restype, function.argtypes = result, arguments
    return library


LIB = load()
