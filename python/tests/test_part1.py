"""Given the C ABI, verify package signatures, errors and Rust result bits."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_dimensional as dim
from ricemath_dimensional import _native

ROOT = Path(__file__).resolve().parents[2]


def test_public_contract(tmp_path: Path) -> None:
    """Given the package, its stubs and version match the public runtime API."""
    stub = ast.parse((ROOT / "python/ricemath_dimensional/__init__.pyi").read_text())
    declared = {node.name for node in stub.body if isinstance(node, ast.FunctionDef)}
    declared.update(
        alias.asname or alias.name
        for node in stub.body
        if isinstance(node, ast.ImportFrom)
        for alias in node.names
    )
    declared.update(
        node.target.id
        for node in stub.body
        if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
    )
    assert set(dim.__all__) <= declared
    for declaration in (node for node in stub.body if isinstance(node, ast.FunctionDef)):
        function = getattr(dim, declaration.name)
        parameters = list(function.__signature__.parameters)
        assert parameters == [a.arg for a in declaration.args.args]
        assert function.__doc__
        assert function.__annotations__
    assert f'version = "{dim.__version__}"' in (ROOT / "Cargo.toml").read_text()

    entries = dim.catalog()
    assert len(entries) == _native.LIB.rm_dimensional_catalog_len()
    assert all(dim.find(entry.symbol) == entry and entry.definition for entry in entries)
    with pytest.raises(dim.InvalidInputError) as caught:
        dim.find("not-a-symbol")
    assert (caught.value.status, caught.value.name, caught.value.position) == (257, "symbol", 0)

    missing = str(tmp_path / "missing-library")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_dimensional"],
        env=os.environ | {"RICEMATH_DIMENSIONAL_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert all(s in result.stderr for s in ("LibraryNotFoundError", missing, "target/release"))


@pytest.mark.parametrize("name", ["reynolds", "grashof", "hartmann"])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_details(name: str, suffix: str) -> None:
    """Given an invalid denominator, each module preserves the C error details."""
    function = getattr(dim, name + suffix)
    args = [1.0] * len(inspect.signature(function).parameters)
    args[-1] = 0.0
    with pytest.raises(dim.InvalidInputError) as caught:
        function(*args)
    error = caught.value
    assert error.position == len(args) - 1
    detail = _native.TYPES["ErrorDetail"]()
    output = (_native.ct.c_float if suffix else _native.ct.c_double)()
    native = getattr(_native.LIB, "rm_dimensional_" + name + suffix)
    assert native.restype is _native.ct.c_int32
    assert len(native.argtypes) == len(args) + 2
    code = native(*args, _native.ct.byref(output), _native.ct.byref(detail))
    assert error.status == 1 + 256 * len(args)
    expected = (code, detail.field.decode(), detail.reason.decode())
    assert (error.status, error.name, error.reason) == expected


@pytest.mark.parametrize("name", [n for n in dim.__all__ if n in _native.SCALARS])
def test_rust_bits(name: str) -> None:
    """Given Rust replay hex bits, every float wrapper preserves both precisions."""
    rows = Path(os.environ["RICEMATH_DIMENSIONAL_RESULTS"]).read_text().splitlines()
    hits = {"f64": 0, "f32": 0}
    for line in rows:
        fields = line.split("\t")
        if len(fields) != 8 or fields[0] != "R" or fields[2] != name or fields[6] != "0":
            continue
        _, precision, _, _, arguments, expected, _, _ = fields
        args = [struct.unpack(">d", bytes.fromhex(x))[0] for x in arguments.split(",")]
        result = getattr(dim, name + ("_f32" if precision == "f32" else ""))(*args)
        # One Rust run supplies hex bits; f32 is compared through struct.pack.
        want = struct.unpack(">d", bytes.fromhex(expected))[0]
        fmt = "<f" if precision == "f32" else "<d"
        assert struct.pack(fmt, result) == struct.pack(fmt, want)
        hits[precision] += 1
    assert min(hits.values()) >= 2
