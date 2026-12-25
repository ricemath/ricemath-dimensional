"""Load the C ABI and declare its complete ordered prototype table."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path

_primitive_names = "i32:int32 i64:int64 u32:uint32 u64:uint64 f64:double size:size_t char:char"
TYPES = {
    name: getattr(ct, "c_" + c)
    for name, c in (pair.split(":") for pair in _primitive_names.split())
}
LAYOUTS = (
    "Dimension exponents:i32:7\nRational num:i64 den:i64\n"
    "Echelon entries:Rational:16:7 pivots:i32:7 rank:i32 variables:i32\n"
    "Factor dimension:Dimension exponent:i32 name:char:8\n"
    "Number symbol:char:8 name:char:32 function:char:16 definition:char:32 "
    "denominator:i32 factor_count:i32 factors:Factor:6\n"
    "ErrorDetail code:i32 set:u32 expected:u64 found:u64 index:u64 "
    "expected_value:f64 found_value:f64 field:char:32 reason:char:128\n"
)


def ctype(kind: str) -> type:
    """Resolve a scalar, array or pointer descriptor in the ABI table."""
    if kind.endswith("*"):
        return ct.POINTER(ctype(kind[:-1]))
    name, *dimensions = kind.split(":")
    value = TYPES[name]
    for length in dimensions:
        value *= int(length)
    return value


for _name, *_fields in map(str.split, LAYOUTS.splitlines()):
    _layout = [(f.split(":", 1)[0], ctype(f.split(":", 1)[1])) for f in _fields]
    TYPES[_name] = type(_name, (ct.Structure,), {"_fields_": _layout})
_scalar_rows = """reynolds rho v l mu;reynolds_kinematic v l nu;mach v c;froude v g l
euler dp rho v;strouhal f l v;knudsen lambda l;weber rho v l sigma;capillary mu v sigma
bond drho g l sigma;prandtl cp mu k;nusselt h l k;biot h l k;peclet v l alpha;stanton h rho v cp
fourier alpha t l
schmidt nu d;sherwood hm l d;lewis alpha d;mass_peclet v l d;grashof g beta dt l nu
rayleigh g beta dt l nu alpha;richardson g beta dt l v;eckert v cp dt;archimedes rho drho g l mu
galilei g l nu;morton g mu drho rho sigma;ohnesorge mu rho sigma l;dean rho v d mu dc
rossby v f l;ekman nu f l;cauchy rho v k_bulk;stokes_number tau v l
hartmann b l sigma_e mu""".replace("\n", ";").split(";")
SCALARS = {name: params for name, _, params in (row.partition(" ") for row in _scalar_rows)}
PROTOTYPES = {}
for _index, (_name, _params) in enumerate(SCALARS.items()):
    if _index == 24:
        _descriptors = (
            "Dimension* size Echelon* size* i64* i64:16* "
            "Rational:16* i32 i64 Rational* char* Number*"
        )
        _codes = dict(zip("ABCDEFGHIJKL", _descriptors.split(), strict=True))
        for _line in """echelon_form ABC;rank ABD;product_dimension ABEBA;nullspace_basis ABFBD
default_repeating ABDBD;pi_groups ABDBGBD;dimension_product AAA
dimension_quotient AAA;dimension_power AHA;rational_new IIJ
rational_checked_add JJJ;rational_checked_sub JJJ;rational_checked_mul JJJ
rational_checked_div JJJ;rational_checked_neg JJ;format_dimension AKBD
parse_dimension KBA;find KBL;catalog BL""".replace("\n", ";").split(";"):
            _exact, _kinds = _line.split()
            _arguments = [ctype(_codes[k]) for k in _kinds] + [ctype("ErrorDetail*")]
            PROTOTYPES[_exact] = (ct.c_int32, _arguments)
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
    """Load the override (only, when set), else `_lib/`, else the repo build, else the pyo3 file."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    filename = f"{'' if sys.platform == 'win32' else 'lib'}ricemath_dimensional_capi{suffix}"
    here = Path(__file__).resolve().parent
    installed = here / "_lib" / filename
    default = here.parents[1] / "target/release" / filename
    override = os.environ.get("RICEMATH_DIMENSIONAL_LIB")
    module = None
    if not override:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
        module = Path(spec.origin) if spec is not None and spec.origin else None
    candidates = [Path(override).resolve()] if override else [installed, default]
    if module is not None:
        candidates.append(module)
    library, last_error = None, None
    for candidate in candidates:
        try:
            library = ct.CDLL(str(candidate))
            break
        except OSError as error:
            last_error = error
    if library is None:
        message = (
            f"RICEMATH_DIMENSIONAL_LIB={override!r}; wheel={installed}; "
            f"repo={default}; module={module}"
        )
        raise LibraryNotFoundError(message) from last_error
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_dimensional_" + name)
        function.restype, function.argtypes = result, arguments
    return library


LIB = load()
