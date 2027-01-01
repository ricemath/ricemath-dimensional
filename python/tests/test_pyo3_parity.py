"""Given the ctypes layer and the pyo3 module, verify names, signatures, bits and errors."""

import array
import ast
import importlib.util
import inspect
import os
import re
import struct
from fractions import Fraction
from pathlib import Path
from types import ModuleType

import pyrmathdimensional as dim
import pytest
from pyrmathdimensional._forms import FORMS

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "python/pyo3/src"
# The public names whose source modules (catalog, nullspace and the exact part of pi) the
# continuation row adds to the pyo3 module.
<<<<<<< HEAD
REMAINING = {
    # The batch calls of this language come with its own task.
    "reynolds_batch",
    "mach_batch",
    "prandtl_batch",
    "nusselt_batch",
=======
# Ratio and integer forms use the C ABI on both backends. Their numerical coverage
# lives in test_number_forms.py, and the test below checks their translated errors.
C_FORMS = {n for n in dim.__all__ if n.endswith(("_ratio", "_i64"))}
REMAINING = C_FORMS | {
>>>>>>> d507ab2983023186025738d7f584478f4cdb99f7
    "catalog",
    "find",
    "nullspace_basis",
    "default_repeating",
    "repeating_by_preference",
    "is_repeating_set",
    "pi_groups",
}


def load() -> ModuleType:
    """Load the built cdylib as pyrmathdimensional._native_pyo3."""
    default = ROOT / "python/pyo3/target/debug/lib_native_pyo3.so"
    path = Path(os.environ.get("RICEMATH_DIMENSIONAL_PYO3", default))
    if not path.exists():
        pytest.skip(f"the pyo3 module is not built: {path}")
    spec = importlib.util.spec_from_file_location("pyrmathdimensional._native_pyo3", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Give the pyo3 module."""
    return load()


def functions() -> list[str]:
    """Give the public function names of the ctypes layer."""
    return [n for n in dim.__all__ if n.islower() and callable(getattr(dim, n))]


def shape(function: object) -> list[tuple[str, object, object]]:
    """Give the names, defaults and kinds of the parameters of a function."""
    params = inspect.signature(function).parameters.values()  # type: ignore[arg-type]
    return [(p.name, p.default, p.kind) for p in params]


def outcome(function: object, *args: object) -> tuple[str, object]:
    """Give the result bits, or the error class name, of one call."""
    try:
        value = function(*args)  # type: ignore[operator]
    except (ValueError, TypeError, ArithmeticError, LookupError) as error:
        return "error", type(error).__name__
    if isinstance(value, float):
        return "float", struct.pack("<d", value)
    return type(value).__name__, value


def test_public_name_and_signature_parity(native: ModuleType) -> None:
    """Given both layers, when the public names are compared, then signatures are equal."""
    names = [n for n in functions() if n not in REMAINING]
    assert len(names) > 90
    for name in names:
        assert shape(getattr(native, name)) == shape(getattr(dim, name)), name
    public = {n for n in dir(native) if callable(getattr(native, n)) and n[0].islower()}
    assert public <= set(functions())
    for name in ("InvalidInputError", "NoValueError", "DimensionalError"):
        assert getattr(native, name).__name__ == getattr(dim, name).__name__


@pytest.mark.parametrize("name", FORMS)
def test_number_forms_keep_native_backend(native: ModuleType, name: str) -> None:
    """Given pyo3, when number forms wrap a scalar, then floats still call its native form."""
    public = vars(dim)["_public"](native)
    args = [1.25] * len(FORMS[name][0])
    for suffix in ("", "_f32"):
        function = public[name + suffix]
        original = getattr(native, name + suffix)
        assert function.__wrapped__ is original
        assert shape(function) == shape(original)
        assert outcome(function, *args) == outcome(original, *args)


SCALARS = [
    n
    for n in functions()
    if all(
        p.annotation is float and p.name != "unknown"
        for p in inspect.signature(getattr(dim, n)).parameters.values()
    )
    and n not in REMAINING
    and inspect.signature(getattr(dim, n)).parameters
]
INPUTS = [1.5, 0.0, -2.0, float("nan"), float("inf"), 3e38, 1e-40]


@pytest.mark.parametrize("name", SCALARS)
def test_f64_and_f32_forms(native: ModuleType, name: str) -> None:
    """Given a scalar function, when both layers get the same inputs, then bits match."""
    count = len(inspect.signature(getattr(dim, name)).parameters)
    for position in range(count):
        for value in INPUTS:
            args = [1.25] * count
            args[position] = value
            assert outcome(getattr(native, name), *args) == outcome(getattr(dim, name), *args)


GROUP = [Fraction(1), Fraction(-1, 2), 2]


def buffers(kind: str, values: list[float]) -> list[object]:
    """Give the values as a list, an array.array, a memoryview and a bytes-like object."""
    packed = array.array(kind, values)
    return [values, packed, memoryview(packed), bytearray(packed.tobytes()), packed.tobytes()]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_buffer_protocol_inputs(native: ModuleType, suffix: str) -> None:
    """Given slices as buffers, when the value functions run, then the bits match ctypes."""
    kind = "f" if suffix else "d"
    for values in buffers(kind, [2.0, 0.5, 3.0]):
        name = "pi_value" + suffix
        assert outcome(getattr(native, name), GROUP, values) == outcome(
            getattr(dim, name), GROUP, values
        )
        name = "prototype_value" + suffix
        model = buffers(kind, [2.0, 4.0, 1.0])[1]
        for unknown in (0, 1, -1):
            assert outcome(getattr(native, name), GROUP, model, values, unknown) == outcome(
                getattr(dim, name), GROUP, model, values, unknown
            )
    exponents = array.array("q", [1, -1])
    variables = [(0, 1, -1), (0, 1)]
    for given in (exponents, memoryview(exponents), [1, -1]):
        assert outcome(native.product_dimension, variables, given) == outcome(
            dim.product_dimension, variables, given
        )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_bad_buffer(native: ModuleType, suffix: str) -> None:
    """Given a wrong item type or a non-contiguous buffer, then the outcome class matches."""
    wide = array.array("d", [2.0, 9.0, 0.5, 9.0, 3.0, 9.0])
    bad: list[object] = [
        array.array("i", [2, 1, 3]),
        memoryview(wide)[::2],
        "abc",
        [1.0, "x", 2.0],
        [2.0],
        None,
    ]
    for values in bad:
        name = "pi_value" + suffix
        assert outcome(getattr(native, name), GROUP, values) == outcome(
            getattr(dim, name), GROUP, values
        )
    for group in ([Fraction(1, 3)] * 3, ["x", 1, 1], [1, 0, 0]):
        name = "pi_value" + suffix
        assert outcome(getattr(native, name), group, [2.0, 0.5, 3.0]) == outcome(
            getattr(dim, name), group, [2.0, 0.5, 3.0]
        )


def test_exact_functions(native: ModuleType) -> None:
    """Given the matrix and notation functions, then results and errors match ctypes."""
    cases = [
        ("rank", ([(1, 0), (0, 1), (1, 1)],)),
        ("rank", ([],)),
        ("rank", ([(1,) * 8],)),
        ("product_dimension", ([(1, 0), (0, 1)], [1, 2, 3])),
        ("format_dimension", ((1, -2, 0, 0, 0, 0, 1), 64)),
        ("format_dimension", ((1, -2), 2)),
        ("format_dimension", ((1,), -1)),
        ("parse_dimension", ("M L^-2",)),
        ("parse_dimension", ("not a dimension",)),
    ]
    for name, args in cases:
        assert outcome(getattr(native, name), *args) == outcome(getattr(dim, name), *args)


def test_gil_release_and_no_unsafe() -> None:
    """Given python/pyo3/src, then each math function detaches and no unsafe code exists."""
    assert "numpy" not in (ROOT / "python/pyo3/Cargo.toml").read_text()
    for path in SRC.glob("*.rs"):
        text = path.read_text()
        assert not re.search(r"\bunsafe\s*(\{|fn|impl)", text), path
        if path.stem not in {"lib", "errors", "convert"}:
            assert text.count("#[pyfunction]") == text.count(".detach("), path


def test_stubs_match(native: ModuleType) -> None:
    """Given the stubs, then each pyo3 name has a stub with the same parameters and defaults."""
    stub = ast.parse((ROOT / "python/pyrmathdimensional/__init__.pyi").read_text())
    stubs = {n.name: n for n in stub.body if isinstance(n, ast.FunctionDef)}
    for name in (n for n in functions() if n not in REMAINING):
        args = stubs[name].args
        params = inspect.signature(getattr(native, name)).parameters.values()
        assert [a.arg for a in args.args] == [p.name for p in params], name
        assert not args.defaults
        assert all(p.default is inspect.Parameter.empty for p in params)


def test_number_forms_with_native_backend(native: ModuleType) -> None:
    """Given pyo3, then C number forms remain available with translated native errors."""
    names = vars(dim)["_public"](native)
    assert names.keys() >= C_FORMS
    assert names["mach"](2, 3) == Fraction(2, 3)
    assert names["mach_ratio"](2, 3) == Fraction(2, 3)
    with pytest.raises(native.InvalidInputError):
        names["mach_ratio"]((1, 0), 1)
