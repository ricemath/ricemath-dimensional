"""Given the list of number forms, verify each form of each function in the Python package."""

import ast
import csv
import operator
import sys
from fractions import Fraction
from operator import itemgetter
from pathlib import Path
from typing import TYPE_CHECKING, cast

import pyrmathdimensional as dim
import pytest
from pyrmathdimensional import _functions
from pyrmathdimensional._forms import FORMS

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[2]
ROWS = [
    r
    for r in csv.DictReader((ROOT / "docs/number-forms.tsv").open(encoding="utf-8"), delimiter="\t")
    if r["f64"] == "yes"
]
SCALARS = [r for r in ROWS if "&" not in r["example"]]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")


def example(row: dict[str, str]) -> list[float]:
    """Return the example of a row as floats."""
    return [float(x.strip().removesuffix("_f64")) for x in row["example"].split(",")]


def names(row: dict[str, str]) -> list[str]:
    """Return the form names that the list keeps for a row."""
    name = row["function"]
    found = [name]
    found += [name + "_f32"] if row["f32"] != "-" else []
    found += [name + "_ratio"] if row["ratio"] != "-" else []
    found += [name + "_i64"] if row["integer"] == "yes" else []
    return found


@pytest.mark.parametrize("row", ROWS, ids=itemgetter("function"))
def test_coverage(row: dict[str, str]) -> None:
    """Given a form of the list, when the package is read, then it has it or the page says why."""
    name = row["function"]
    assert hasattr(dim, name + "_f32") == (row["f32"] != "-")
    for form in ("ratio", "i64"):
        kept = row["ratio"] != "-" if form == "ratio" else row["integer"] == "yes"
        assert hasattr(dim, f"{name}_{form}") == kept
        assert f"{name}_{form}" in dim.__all__ or not kept
    if "-" in (row["ratio"], row["integer"]):
        assert name in README


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
def test_forms_match_plain(row: dict[str, str]) -> None:
    """Given the example of a row, when each form runs, then it equals the plain function."""
    name, args = row["function"], example(row)
    plain = getattr(dim, name)(*args)
    assert plain == getattr(dim, name)(*map(float, args))
    assert getattr(dim, name + "_f32")(*args) == pytest.approx(plain, rel=1e-5)
    if row["ratio"] != "-":
        exact = [Fraction(repr(x)) for x in args]
        try:
            ratio = getattr(dim, name + "_ratio")(*exact)
        except dim.NoValueError:
            expected = exact_formula(row, exact)
            assert max(abs(expected.numerator), expected.denominator) >= 2**63
        else:
            assert float(ratio) == pytest.approx(plain, rel=1e-12)
            assert isinstance(ratio, Fraction) == (row["ratio"] == "exact")
            if row["ratio"] == "exact":
                assert ratio == exact_formula(row, exact)
            assert getattr(dim, name)(*exact) == ratio
    if row["integer"] == "yes":
        whole = [Fraction(repr(x)).numerator for x in args]
        result = getattr(dim, name + "_i64")(*whole)
        assert result == getattr(dim, name + "_ratio")(*whole)
        assert float(result) == pytest.approx(getattr(dim, name)(*map(float, whole)))
        assert getattr(dim, name)(*whole) == result


def test_big_integer_is_error_or_exact() -> None:
    """Given 2^53 + 1, then a rounded form errors and an exact form holds."""
    big = 2**53 + 1
    with pytest.raises(dim.InvalidInputError):
        dim.froude_ratio(big, 1, 1)
    with pytest.raises(ValueError, match="not exactly a float"):
        dim.reynolds(big, 1.0, 1.0, 1.0)
    assert dim.reynolds_ratio(big, 1, 1, 1) == big
    assert dim.reynolds(big, 1, 1, 1) == big


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
def test_float_dispatch_preserves_plain_bits(row: dict[str, str]) -> None:
    """Given float inputs, when dispatched by name or keyword, then the original bits remain."""
    name, args = row["function"], example(row)
    original = getattr(_functions, name)(*args)
    dispatched = getattr(dim, name)
    assert dispatched(*args).hex() == original.hex()
    keywords = dict(zip(FORMS[name][0], args, strict=True))
    assert dispatched(**keywords).hex() == original.hex()


def test_zero_denominator_and_bool() -> None:
    """Given a denominator of 0 or a bool, when a form runs, then the result is an error."""
    with pytest.raises(dim.InvalidInputError):
        dim.reynolds_ratio((1, 0), 1, 1, 1)
    for suffix in ("", "_f32", "_ratio", "_i64"):
        with pytest.raises(TypeError):
            getattr(dim, "reynolds" + suffix)(bool(1), 1, 1, 1)
    with pytest.raises(OverflowError):
        dim.reynolds_i64(2**63, 1, 1, 1)


def test_float32_range_and_numpy() -> None:
    """Given a value above the f32 range, then the f32 form errors; numpy.float32 picks it."""
    with pytest.raises(dim.InvalidInputError):
        dim.reynolds_f32(3.5e38, 1.0, 1.0, 1.0)
    numpy = pytest.importorskip("numpy")
    args = [numpy.float32(x) for x in (2, 3, 5, 7)]
    assert dim.reynolds(*args) == numpy.float32(dim.reynolds_f32(2.0, 3.0, 5.0, 7.0))
    assert "numpy" in sys.modules


def test_exact_ratio_value() -> None:
    """Given whole numbers, when a ratio form runs, then the result is the exact Fraction."""
    assert dim.reynolds(2, 3, 5, 7) == Fraction(30, 7)
    assert dim.reynolds_ratio(Fraction(1, 2), 3, 5, 7) == Fraction(15, 14)


def test_integer_form_refuses_fraction_and_pair() -> None:
    """Given a non-int whole value, when the integer form runs, then it refuses the value."""
    for value in (Fraction(2), (2, 1), True):
        with pytest.raises(TypeError):
            cast("Callable[..., object]", dim.reynolds_i64)(value, 3, 5, 7)


def test_representable_large_integer_in_mixed_call() -> None:
    """Given an exactly representable integer, when mixed with floats, then it stays exact."""
    big = 2**54
    assert dim.mach(big, 1.0) == float(big)


def test_generated_dispatch_hints() -> None:
    """Given a same-name ratio call, when hints are read, then they include its exact result."""
    stub = (ROOT / "python/pyrmathdimensional/__init__.pyi").read_text(encoding="utf-8")
    assert "def mach(v: int | Fraction, c: int | Fraction) -> Fraction:" in stub
    assert stub.startswith("# @generated")


def exact_formula(row: dict[str, str], args: list[Fraction]) -> Fraction:
    """Evaluate the catalog formula independently with exact Python arithmetic."""
    values = dict(zip(FORMS[row["function"]][0], args, strict=True))
    operations = {ast.Mult: operator.mul, ast.Div: operator.truediv}

    def visit(node: ast.AST) -> Fraction:
        if isinstance(node, ast.Name):
            return values[node.id]
        assert isinstance(node, ast.BinOp)
        return operations[type(node.op)](visit(node.left), visit(node.right))

    return visit(ast.parse(row["formula"], mode="eval").body)


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
def test_numpy_dispatch_each_example(row: dict[str, str]) -> None:
    """Given each scalar example in float32, then its name selects the f32 calculation."""
    numpy = pytest.importorskip("numpy")
    args = [numpy.float32(x) for x in example(row)]
    result = getattr(dim, row["function"])(*args)
    expected = getattr(dim, row["function"] + "_f32")(*map(float, args))
    assert isinstance(result, numpy.float32)
    assert result.tobytes() == numpy.float32(expected).tobytes()


def test_list_examples_keep_f32() -> None:
    """Given the list-input examples, then both existing precisions stay available."""
    for suffix in ("", "_f32"):
        assert getattr(dim, "pi_value" + suffix)([Fraction(-1)], [4.0]) == 0.25
        assert getattr(dim, "prototype_value" + suffix)([Fraction(1)], [4.0], [1.0], 0) == 4.0


def test_dispatch_does_not_import_numpy(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no loaded numpy, when dispatch runs, then numpy remains unloaded."""
    monkeypatch.delitem(sys.modules, "numpy", raising=False)
    assert dim.mach(2.0, 4.0) == 0.5
    assert dim.mach(2, 4) == Fraction(1, 2)
    assert "numpy" not in sys.modules


@pytest.mark.parametrize(
    "row", [r for r in SCALARS if r["ratio"] == "rounded"], ids=itemgetter("function")
)
def test_rounded_forms_reject_inexact_integer(row: dict[str, str]) -> None:
    """Given 2^53 + 1, when any rounded form runs, then it reports invalid input."""
    name = row["function"]
    args = [1] * len(FORMS[name][0])
    args[0] = 2**53 + 1
    for suffix in ("", "_ratio", "_i64"):
        with pytest.raises(dim.InvalidInputError):
            getattr(dim, name + suffix)(*args)
