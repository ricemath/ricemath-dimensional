"""Given the Rust replay lines, every fixture row gives the same bits, status and detail field."""

import os
import struct
import sys
from collections.abc import Callable, Iterable
from fractions import Fraction
from functools import cache
from itertools import starmap
from pathlib import Path
from typing import NamedTuple

import pyrmathdimensional as dim
import pytest

VARIABLE = "RICEMATH_DIMENSIONAL_RESULTS"
LINE_FIELDS = 8
BASE_COUNT = 7
CAPACITY = 16
MAX_REPORTED = 10
KIND_MASK = 255

Adapter = Callable[[Callable[..., object], list[float]], list[float]]


class Line(NamedTuple):
    """One `R` line: precision, function, case, argument values, result bits, status, field."""

    precision: str
    function: str
    case: str
    args: list[float]
    results: str
    status: int
    field: str


def bits_text(values: list[float]) -> str:
    """Give the 16 hex digits of the bits of each value, comma-separated; `-` for none."""
    if not values:
        return "-"
    return ",".join(f"{struct.unpack('>Q', struct.pack('>d', x))[0]:016x}" for x in values)


def values_of(text: str) -> list[float]:
    """Decode a comma-separated list of 16 hex digit bit patterns; `-` is the empty list."""
    if text == "-":
        return []
    return [struct.unpack(">d", bytes.fromhex(x))[0] for x in text.split(",")]


def decode_line(text: str) -> Line:
    """Decode one `R` line of the results file."""
    fields = text.split("\t")
    if len(fields) != LINE_FIELDS or fields[0] != "R":
        message = f"not an R line: {text!r}"
        raise ValueError(message)
    _, precision, function, case, arguments, results, status, field = fields
    return Line(precision, function, case, values_of(arguments), results, int(status), field)


@cache
def read_results() -> tuple[tuple[Line, ...], tuple[str, ...], int | None]:
    """Read the results file: the `R` lines, the other lines and the `END` count."""
    name = os.environ.get(VARIABLE)
    if not name:
        pytest.fail(f"the environment variable {VARIABLE} is not set", pytrace=False)
    lines, others, end = [], [], None
    for text in Path(name).read_text(encoding="utf-8").splitlines():
        if text.startswith("R\t"):
            lines.append(decode_line(text))
        elif text.startswith("END "):
            end = int(text.split()[1])
        elif text:
            others.append(text)
    return tuple(lines), tuple(others), end


def _dims(flat: list[float]) -> list[tuple[int, ...]]:
    """Split a flat list of exponents into dimensions: 7 for each."""
    return [
        tuple(int(x) for x in flat[i : i + BASE_COUNT]) for i in range(0, len(flat), BASE_COUNT)
    ]


def _head(args: list[float]) -> tuple[list[tuple[int, ...]], list[float]]:
    """Split `[n, 7 n exponents, rest...]` into the dimensions and the rest."""
    end = 1 + BASE_COUNT * int(args[0])
    return _dims(args[1:end]), args[end:]


def _group(args: list[float]) -> tuple[list[Fraction], list[float]]:
    """Split `[k, 2 k group values, rest...]` into the group and the rest."""
    end = 1 + 2 * int(args[0])
    pairs = [(int(args[i]), int(args[i + 1])) for i in range(1, end, 2)]
    return list(starmap(Fraction, pairs)), args[end:]


def _ints(values: list[float]) -> list[int]:
    """Convert the values to integers."""
    return [int(x) for x in values]


def _list(function: Callable[..., Iterable[float]], *args: object) -> list[float]:
    """Call and give the flat result list of integers."""
    return list(function(*args))


def _with_head(
    function: Callable[..., Iterable[float]], args: list[float], tail: int
) -> list[float]:
    """Call a function of the layout `[n, dimensions, indices...]` with a capacity."""
    variables, rest = _head(args)
    return _list(function, variables, _ints(rest), *([CAPACITY] if tail else []))


def _pi_groups(
    function: Callable[..., Iterable[Iterable[Fraction]]], args: list[float]
) -> list[float]:
    """Call `pi_groups`; the result is the numerator and denominator of each value."""
    variables, rest = _head(args)
    rows = function(variables, _ints(rest), CAPACITY)
    return [float(x) for row in rows for q in row for x in (q.numerator, q.denominator)]


def _prototype(function: Callable[..., float], args: list[float]) -> list[float]:
    """Call `prototype_value`: group, model, prototype and the index of the unknown."""
    group, rest = _group(args)
    k = len(group)
    return [function(group, rest[:k], rest[k : 2 * k], int(rest[2 * k]))]


def _find(function: Callable[..., object], args: list[float]) -> list[float]:
    """Call `find`; the result is the index of the entry in the catalog."""
    entry = function(bytes(int(x) for x in args).decode("utf-8"))
    return [float(dim.catalog().index(entry))]


SCALARS = """reynolds reynolds_kinematic mach froude euler strouhal knudsen weber capillary bond
archimedes galilei morton ohnesorge dean rossby ekman cauchy stokes_number hartmann grashof
rayleigh richardson eckert prandtl nusselt biot peclet stanton fourier jakob stefan graetz
boiling schmidt sherwood lewis mass_peclet damkohler thiele_modulus mass_stanton mass_biot"""

# One entry for each function of the results file: the adapter turns the values of the line
# into the call of the package function and its result into the values of the line. The
# integer arguments are converted in the adapters: the dimension exponents, the counts, the
# indices, the group values, the bytes of a text and the index of the unknown.
TABLE: dict[str, Adapter] = {name: lambda f, a: [f(*a)] for name in SCALARS.split()} | {
    "rank": lambda f, a: [float(f(_dims(a)))],
    "product_dimension": lambda f, a: _list(f, _head(a)[0], _ints(_head(a)[1])),
    # Rust capacity counts text bytes; the C ABI also reserves a trailing NUL byte; the pyo3
    # module takes the Rust capacity.
    "format_dimension": lambda f, a: [
        float(b)
        for b in f(
            tuple(int(x) for x in a[:BASE_COUNT]),
            int(a[BASE_COUNT]) + (vars(dim)["BACKEND"] != "pyo3"),
        ).encode()
    ],
    "parse_dimension": lambda f, a: _list(f, bytes(int(x) for x in a).decode("utf-8")),
    "nullspace_basis": lambda f, a: [float(x) for row in f(_dims(a), CAPACITY) for x in row],
    "default_repeating": lambda f, a: _list(f, _dims(a), CAPACITY),
    "repeating_by_preference": lambda f, a: _with_head(f, a, 1),
    "is_repeating_set": lambda f, a: [float(f(_head(a)[0], _ints(_head(a)[1])))],
    "pi_groups": _pi_groups,
    "pi_value": lambda f, a: [f(_group(a)[0], _group(a)[1])],
    "prototype_value": _prototype,
    "find": _find,
    "catalog": lambda _f, _a: [float(len(dim.catalog()))],
}


def c_status(line: Line) -> int:
    """Translate core argument positions to C positions, including slice lengths.

    The Rust replay calls the core directly. Python preserves the C status, whose
    positions count both the pointer and length of each slice (docs/c-api.md).
    Keep the kind and check the complete translated status, independently of field.
    """
    positions = {
        "product_dimension": (0, 2),
        "nullspace_basis": (0, 2),
        "default_repeating": (0, 2),
        "repeating_by_preference": (0, 2, 4),
        "is_repeating_set": (0, 2),
        "pi_groups": (0, 2, 4),
        "pi_value": (0, 2),
        "prototype_value": (0, 2, 4, 6),
    }
    position = (line.status >> 8) - 1
    if position < 0 or line.function not in positions:
        return line.status
    return (line.status & 255) + 256 * (positions[line.function][position] + 1)


def replay(line: Line) -> tuple[int, str, str]:
    """Call the package with the values of a line: the status, result bits and detail field."""
    function = getattr(dim, line.function)
    if line.precision == "f32":
        function = getattr(dim, line.function + "_f32", function)
    try:
        values = TABLE[line.function](function, line.args)
    except dim.DimensionalError as error:
        return error.status, "-", error.name or "-"
    return 0, bits_text(values), "-"


def compare(line: Line) -> str | None:
    """Compare one line with the package call; the difference as text, or None if equal."""
    if line.function not in TABLE:
        return f"{line.case}: {line.function} has no table entry"
    try:
        got = replay(line)
    except (ArithmeticError, TypeError, ValueError, IndexError) as error:
        return f"{line.case}: {line.function} raised {error!r}"
    want = (c_status(line), line.results if line.status == 0 else "-", line.field)
    if vars(dim)["BACKEND"] == "pyo3":
        # The pyo3 errors carry the error kind as the status; the argument is in the field.
        got, want = (got[0] & KIND_MASK, *got[1:]), (want[0] & KIND_MASK, *want[1:])
    if got == want:
        return None
    return f"{line.case}: {line.function} ({line.precision}) want {want}, got {got}"


def test_fixture_rows_replay() -> None:
    """Given the Rust replay, every row through the package has equal bits, status and field."""
    lines, _, _ = read_results()
    assert lines, f"{VARIABLE} holds no R line"
    differences = [d for d in map(compare, lines) if d is not None]
    shown = "\n".join(differences[:MAX_REPORTED])
    assert not differences, f"{len(differences)} of {len(lines)} lines differ; first:\n{shown}"


def test_every_function_covered() -> None:
    """Given the results file, every function has a table entry and the R count equals END."""
    lines, _, end = read_results()
    missing = sorted({line.function for line in lines} - TABLE.keys())
    assert not missing, f"functions without a table entry: {missing}"
    assert end is not None, "the results file has no END line"
    assert len(lines) == end


EXTENSION_NAMES = (
    "archimedes galilei morton ohnesorge dean rossby ekman cauchy stokes_number hartmann "
    "jakob stefan graetz boiling damkohler thiele_modulus mass_stanton mass_biot "
    "pi_value prototype_value repeating_by_preference is_repeating_set"
)
EXTENSIONS = EXTENSION_NAMES.split()


def test_extension_rows_replayed_through_ctypes() -> None:
    """Given tests/data rows in the results file, each extension function has f64 and f32 rows."""
    lines, _, _ = read_results()
    seen = {(line.function, line.precision) for line in lines}
    missing = [
        (name, precision)
        for name in EXTENSIONS
        for precision in ("f64", "f32")
        if name not in ("repeating_by_preference", "is_repeating_set") or precision == "f64"
        if (name, precision) not in seen
    ]
    assert not missing, f"extension rows missing from the replay: {missing}"
    extension_lines = [line for line in lines if line.function in EXTENSIONS]
    assert any(line.status != 0 for line in extension_lines)
    differences = [d for d in map(compare, extension_lines) if d is not None]
    assert not differences, "\n".join(differences[:MAX_REPORTED])


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, reading fails with a message naming the variable."""
    monkeypatch.delenv(VARIABLE, raising=False)
    read_results.cache_clear()
    try:
        with pytest.raises(pytest.fail.Exception, match=VARIABLE):
            read_results()
    finally:
        read_results.cache_clear()


def test_comparison_rejects_changed_status_bits_and_field() -> None:
    """Given replay rows, changing a status, result bit or detail field fails comparison."""
    lines, _, _ = read_results()
    error = next(line for line in lines if line.function == "pi_groups" and line.status == 513)
    assert c_status(error) == 769
    assert compare(error) is None
    assert compare(error._replace(status=error.status + 1)) is not None
    if vars(dim)["BACKEND"] == "ctypes":
        assert compare(error._replace(status=257)) is not None
    assert compare(error._replace(field="vars")) is not None
    success = next(line for line in lines if line.status == 0 and line.results != "-")
    assert compare(success) is None
    bits = success.results.split(",")
    bits[0] = f"{int(bits[0], 16) ^ 1:016x}"
    assert compare(success._replace(results=",".join(bits))) is not None


def test_backend_is_pyo3_when_required() -> None:
    """Given RICEMATH_DIMENSIONAL_BACKEND, the replay above ran through that backend."""
    required = os.environ.get("RICEMATH_DIMENSIONAL_BACKEND")
    if required is None:
        pytest.skip("RICEMATH_DIMENSIONAL_BACKEND is not set")
    assert required == vars(dim)["BACKEND"]
    if required == "pyo3":
        native = sys.modules["pyrmathdimensional._native_pyo3"]
        assert vars(dim.reynolds)["__wrapped__"] is native.reynolds
        assert vars(dim.reynolds_f32)["__wrapped__"] is native.reynolds_f32
