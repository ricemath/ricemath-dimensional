"""Given measured inputs, the Python functions propagate them through the C _propagate path."""

import ast
import ctypes
import math
import struct
import sys
import warnings
from pathlib import Path
from typing import Any

import pyrmathdimensional as _dim
import pytest
from pyrmathdimensional import _functions, _uncertain

dim: Any = _dim
ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "tests/data/uncertain_reference.tsv"


class Aff:
    """Offline measured number: nominal plus a linear form over independent unit atoms."""

    def __init__(self, nominal: float, atoms: dict) -> None:
        """Keep the nominal value and the coefficient of each atom."""
        self.nominal, self.atoms = nominal, atoms

    @property
    def std_dev(self) -> float:
        """Root of the sum of squares of the coefficients."""
        return math.sqrt(sum(c * c for c in self.atoms.values()))

    def covariance(self, other: "Aff") -> float:
        """Sum over shared atoms."""
        return sum(c * other.atoms.get(k, 0.0) for k, c in self.atoms.items())

    def __add__(self, other: "float | Aff") -> "Aff":
        """Add a number or a measured number."""
        o = other if isinstance(other, Aff) else Aff(other, {})
        keys = self.atoms.keys() | o.atoms.keys()
        atoms = {k: self.atoms.get(k, 0.0) + o.atoms.get(k, 0.0) for k in keys}
        return Aff(self.nominal + o.nominal, atoms)

    __radd__ = __add__

    def __neg__(self) -> "Aff":
        """Negate."""
        return Aff(-self.nominal, {k: -c for k, c in self.atoms.items()})

    def __sub__(self, other: "float | Aff") -> "Aff":
        """Subtract a number or a measured number."""
        return self + -other

    def __rmul__(self, factor: float) -> "Aff":
        """Scale by a number."""
        return Aff(factor * self.nominal, {k: factor * c for k, c in self.atoms.items()})


def measured(value: float, sd: float, name: str) -> Aff:
    """Make an independent measured number."""
    return Aff(value, {name: sd} if sd else {})


def rows() -> list[tuple[str, list[float], list[float], float, float]]:
    """Read the reference rows: name, values, deviations, correlation, output deviation."""
    out = []
    for line in REFERENCE.read_text().splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        name = f[0].split("::")[1]
        out.append(
            (name, *(list(map(float, f[i].split(","))) for i in (1, 2)), float(f[3]), float(f[5]))
        )
    return out


def correlated(values: list[float], sds: list[float], rho: float) -> list[Aff]:
    """Make inputs with one pairwise correlation rho through a shared atom."""
    shared, own = math.sqrt(rho), math.sqrt(1 - rho)
    return [
        Aff(v, {"z": s * shared, f"z{i}": s * own} if rho else {f"z{i}": s})
        for i, (v, s) in enumerate(zip(values, sds, strict=True))
    ]


def bits(x: float) -> bytes:
    """Pack a double."""
    return struct.pack("<d", x)


def test_plain_calls_unchanged() -> None:
    """Given plain numbers, the result and errors are those of the plain path."""
    assert "pyrmathuncertain" not in sys.modules
    assert dim.mach(2.0, 4.0) == 0.5
    with pytest.raises(dim.InvalidInputError):
        dim.mach(2.0, -4.0)
    with pytest.raises(ctypes.ArgumentError):
        dim.mach("a", 4.0)
    assert list(dim.mach.__signature__.parameters) == ["v", "c"]


def test_reference_rows() -> None:
    """Given the reference TSV, measured inputs give the plain bits and reference deviation."""
    table = rows()
    assert len(table) == 168
    for name, values, sds, rho, expected in table:
        inputs = correlated(values, sds, rho)
        result = getattr(dim, name)(*inputs)
        plain = getattr(dim, name)(*values)
        assert bits(result.nominal) == bits(plain), name
        assert result.std_dev == pytest.approx(expected, rel=1e-8), name


def test_individual_mixed_and_exact_inputs() -> None:
    """Given one measured input in place of a plain one, only that input contributes."""
    one = dim.reynolds(1.25, measured(1.625, 0.0001625, "v"), 2.0, 2.375)
    assert one.std_dev == pytest.approx(1.052631578947368 * 0.0001625, rel=1e-9)
    zero = dim.reynolds(measured(1.25, 0.0, "a"), 1.625, 2.0, 2.375)
    assert zero.std_dev == 0.0
    exact = dim.mach(measured(2.0, 0.0, "a"), measured(4.0, 0.0, "b"))
    assert exact.nominal == 0.5
    assert exact.std_dev == 0.0


def test_correlations_cancel() -> None:
    """Given one input reused in two calls, the difference has the combined derivative."""
    x = measured(2.0, 0.25, "x")
    first, second = dim.mach(x, 4.0), dim.mach(x, 4.0)
    assert (first - second).std_dev == 0.0
    other = dim.mach(x, 8.0)
    assert (first - other).std_dev == pytest.approx(0.25 * abs(1 / 4 - 1 / 8))
    both = dim.mach(x, measured(4.0, 0.0, "c"))
    assert both.std_dev == first.std_dev
    matrix = _uncertain.correlations([x, x])
    assert matrix is not None
    assert list(matrix) == [1.0, 1.0, 1.0, 1.0]
    assert _uncertain.correlations([x, measured(4.0, 0.5, "y")]) is None


@pytest.mark.parametrize("bad", [-1.0, math.inf, math.nan])
def test_bad_std_dev_names_std_dev(bad: float) -> None:
    """Given a negative, infinite or NaN deviation, the error names std_dev and the input."""
    with pytest.raises(_uncertain.BadStdDevError) as caught:
        dim.mach(2.0, _Raw(4.0, bad))
    assert caught.value.name == "std_dev"
    error: Any = caught.value
    assert error.input == "c"
    assert isinstance(caught.value, ValueError)


class _Raw:
    """A measured number whose deviation is set directly."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Keep both numbers."""
        self.nominal, self.std_dev = nominal, std_dev


def test_c_errors_name_input() -> None:
    """Given an out-of-range nominal, the plain error of C keeps its input name."""
    with pytest.raises(dim.InvalidInputError) as caught:
        dim.mach(measured(2.0, 0.1, "a"), measured(-4.0, 0.1, "b"))
    assert caught.value.name == "c"


def test_near_limit_warning() -> None:
    """Given an interval that leaves the range, NearLimitWarning names the input."""
    assert issubclass(dim.NearLimitWarning, UserWarning)
    with pytest.warns(dim.NearLimitWarning, match=r"\bv\b"):
        result = dim.mach(measured(0.1, 0.1, "v"), 4.0)
    assert result.nominal == dim.mach(0.1, 4.0)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        dim.mach(measured(2.0, 0.01, "v"), 4.0)


def test_unavailable_outputs_and_printing() -> None:
    """Given available and unavailable outputs, fields, reasons and errors are visible."""
    result = _uncertain.construct_result({"value": (1.5, 0.25), "other": "slope jumps"})
    assert (result.value, result.std_dev) == (1.5, 0.25)
    assert result.unavailable == {"other": "slope jumps"}
    assert "other unavailable: slope jumps" in str(result)
    gone = _uncertain.construct_result({"value": (1.5, 0.25)})
    assert gone.unavailable == {}
    with pytest.raises(dim.UnavailableOutputError):
        _uncertain.construct_result({"value": "slope jumps"})
    with pytest.raises(dim.UnavailableOutputError):
        _uncertain.construct_result({"a": "x", "b": "y"})


def test_stubs_and_batch() -> None:
    """Given the stubs, each plain overload precedes its uncertain one; batch elements fail."""
    tree = ast.parse((ROOT / "python/pyrmathdimensional/__init__.pyi").read_text())
    defs = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "mach"]
    assert len(defs) == 4
    assert defs[0].returns is not None
    assert ast.unparse(defs[0].returns) == "Fraction"
    defs = defs[1:]
    assert ast.unparse(defs[0].args.args[0].annotation or ast.Pass()) == "float"
    assert "_Num" in ast.unparse(defs[-1].args.args[0].annotation or ast.Pass())
    for node in defs:
        assert [ast.unparse(d) for d in node.decorator_list] == ["overload"]
    with pytest.raises(TypeError, match="uncertain array elements"):
        dim.pi_value([1, -1], [measured(1.0, 0.1, "a"), 2.0])
    assert "pi_value" not in _functions.UNCERTAIN_SCALARS
