"""Given part-two inputs, bindings preserve Rust results and C error details."""

import ctypes as ct
import os
import struct
from fractions import Fraction
from pathlib import Path

import pytest
import ricemath_dimensional as dim
from ricemath_dimensional import _functions as wrappers
from ricemath_dimensional import _native
from test_part1 import test_rust_bits as replay_bits

NAMES = """prandtl nusselt biot peclet stanton fourier jakob stefan graetz boiling
schmidt sherwood lewis mass_peclet damkohler thiele_modulus mass_stanton mass_biot"""
SCALARS = NAMES.split()


@pytest.mark.parametrize("name", SCALARS)
def test_scalar_bits(name: str) -> None:
    """Given Rust replay hex, every scalar preserves bits for two or more inputs."""
    replay_bits(name)


@pytest.mark.parametrize("name", ["pi_value", "prototype_value"])
def test_pi_bits(name: str) -> None:
    """Given one Rust run's hex bits, pi evaluation preserves f64 and f32 bits."""
    hits = {"f64": 0, "f32": 0}
    for line in Path(os.environ["RICEMATH_DIMENSIONAL_RESULTS"]).read_text().splitlines():
        fields = line.split("\t")
        if len(fields) != 8 or fields[2] != name or fields[6] != "0":
            continue
        precision, arguments, expected = fields[1], fields[4], fields[5]
        args = [struct.unpack(">d", bytes.fromhex(x))[0] for x in arguments.split(",")]
        n = int(args[0])
        group = [Fraction(int(args[1 + 2 * i]), int(args[2 + 2 * i])) for i in range(n)]
        rest = args[1 + 2 * n :]
        inputs = (
            [group, rest]
            if name == "pi_value"
            else [group, rest[:n], rest[n : 2 * n], int(rest[-1])]
        )
        value = getattr(dim, name + ("_f32" if precision == "f32" else ""))(*inputs)
        want = struct.unpack(">d", bytes.fromhex(expected))[0]
        # Hex values come from a Rust run; pack f32 to compare bits at that precision.
        fmt = "<f" if precision == "f32" else "<d"
        assert struct.pack(fmt, value) == struct.pack(fmt, want)
        hits[precision] += 1
    assert min(hits.values()) >= 2


@pytest.mark.parametrize("scale", [1, 2])
def test_exact_functions(scale: int) -> None:
    """Given two scaled dimension systems, exact operations preserve core results."""
    length, time = (0, scale, 0, 0, 0, 0, 0), (0, 0, 1, 0, 0, 0, 0)
    area = (0, 2 * scale, 0, 0, 0, 0, 0)
    variables = [area, length, time]
    assert dim.rank(vars_=variables) == 2
    assert dim.product_dimension(variables, [1, -2, 0]) == (0,) * 7
    assert dim.default_repeating(variables, 2) == (0, 2)
    assert dim.repeating_by_preference(variables, [1, 0, 2], 2) == (1, 2)
    assert dim.is_repeating_set(variables, [1, 2]) is True
    assert dim.is_repeating_set(variables, [0, 1]) is False
    assert dim.nullspace_basis(variables, 1) == ((-1, 2, 0),)
    assert dim.pi_groups(variables, [0, 2], 1) == ((Fraction(-1, 2), 1, 0),)
    text = f"L^{2 * scale}"
    assert dim.format_dimension(area, 99) == text
    assert dim.parse_dimension(text) == area


@pytest.mark.parametrize(
    ("name", "inputs", "position"),
    [
        ("nusselt", [1, 1, 0], 2),
        ("schmidt", [1, 0], 1),
        ("rank", [[]], 0),
        ("parse_dimension", ["invalid"], 0),
        ("nullspace_basis", [[(0,) * 7], 0], 2),
        ("pi_groups", [[(0,) * 7], [0, 0], 1], 2),
    ],
)
def test_module_errors(name: str, inputs: list, position: int) -> None:
    """Given each module's invalid input, exceptions copy this C call's details."""
    detail, count = _native.TYPES["ErrorDetail"](), ct.c_size_t()
    if name in SCALARS:
        args, result = inputs.copy(), ct.c_double()
    elif name == "parse_dimension":
        text = inputs[0].encode()
        args, result = [ct.c_char_p(text), len(text)], _native.TYPES["Dimension"]()
    else:
        args, result = wrappers.matrix_arguments(name, inputs, count)
    if not isinstance(result, ct.Array):
        args.append(ct.byref(result))
    code = getattr(_native.LIB, "rm_dimensional_" + name)(*args, ct.byref(detail))
    with pytest.raises(dim.InvalidInputError) as caught:
        getattr(dim, name)(*inputs)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        position,
    )
    assert code == 1 + 256 * (position + 1)


@pytest.mark.parametrize("capacity", [0, -1])
def test_text_capacity(capacity: int) -> None:
    """Given an unusable text capacity, formatting fails before returning text."""
    with pytest.raises((ValueError, dim.InvalidInputError)):
        dim.format_dimension((0, 2, 0, 0, 0, 0, 0), capacity)
