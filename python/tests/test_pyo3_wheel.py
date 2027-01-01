"""Given the maturin wheel, the package uses the pyo3 module, else the ctypes layer."""

import importlib
import os
import sys
import tomllib
import zipfile
from pathlib import Path

import pyrmathdimensional as dim
import pytest
import yaml
from pyrmathdimensional import _errors, _functions

ROOT = Path(__file__).resolve().parents[2]


def test_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when the package is imported, then pyo3 is in use."""
    if os.environ.get("RICEMATH_DIMENSIONAL_BACKEND") != "pyo3":
        pytest.skip(
            "not the installed wheel (RICEMATH_DIMENSIONAL_BACKEND is not pyo3)"
        )
    native = sys.modules["pyrmathdimensional._native_pyo3"]
    assert vars(dim)["BACKEND"] == "pyo3"
    assert native.__file__ is not None
    assert Path(native.__file__).name.startswith("_native_pyo3.")
    assert dim.reynolds is native.reynolds
    assert dim.DimensionalError is native.DimensionalError
    with pytest.raises(dim.DimensionalError) as raised:
        dim.find("no such number")
    assert raised.value.kind_name


def test_ctypes_fallback(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no importable pyo3 module, then the ctypes layer gives every public name."""
    monkeypatch.setitem(sys.modules, "pyrmathdimensional._native_pyo3", None)
    monkeypatch.delattr(dim, "_native_pyo3", raising=False)
    try:
        importlib.reload(dim)
        assert vars(dim)["BACKEND"] == "ctypes"
        assert dim.__all__ == _functions.__all__
        missing = [
            n
            for n in _functions.__all__
            if getattr(getattr(dim, n), "__wrapped__", getattr(dim, n))
            is not getattr(_functions, n)
            and getattr(dim, n) is not getattr(_functions, n)
        ]
        assert not missing, missing
        with pytest.raises(_errors.InvalidInputError):
            dim.reynolds(-1.0, 1.0, 1.0, 1.0)
    finally:
        monkeypatch.undo()
        importlib.reload(dim)


def test_pyproject_uses_maturin() -> None:
    """Given python/pyproject.toml, then maturin builds the pyo3 module with abi3."""
    project = tomllib.loads(
        (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    )
    assert project["build-system"]["build-backend"] == "maturin"
    maturin = project["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathdimensional._native_pyo3"
    cargo = (ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8")
    assert 'pyo3 = { version = "=0.30.1", features = ["extension-module"] }' in cargo
    assert 'default = ["abi3"]' in cargo
    assert 'abi3 = ["pyo3/abi3-py311"]' in cargo


def test_wheel_contents() -> None:
    """Given the built wheel, then it holds the pyo3 module and the ctypes layer files."""
    name = os.environ.get("RICEMATH_DIMENSIONAL_WHEEL")
    if not name:
        pytest.skip("RICEMATH_DIMENSIONAL_WHEEL is not set")
    assert "-abi3-" in Path(name).name
    files = zipfile.ZipFile(name).namelist()
    assert any(f.startswith("pyrmathdimensional/_native_pyo3.") for f in files)
    layer = (
        "_functions.py",
        "_native.py",
        "_errors.py",
        "__init__.py",
        "_lib/libricemath",
    )
    for part in layer:
        assert any(f.startswith("pyrmathdimensional/" + part) for f in files), part


def test_workflow_publishes_only_on_py_tag() -> None:
    """Given wheels.yml, then local jobs build every platform.

    Only the publish job publishes, on a py-v tag, with no secret.
    """
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    workflow = yaml.safe_load(text)
    jobs = workflow["jobs"]
    wheels = jobs["wheels"]
    assert "uses" not in wheels
    assert wheels["steps"]
    platforms = {entry["name"] for entry in wheels["strategy"]["matrix"]["include"]}
    assert platforms == {
        "linux-x86_64",
        "linux-aarch64",
        "linux-i686",
        "musllinux-x86_64",
        "musllinux-aarch64",
        "macos-x86_64",
        "macos-arm64",
        "windows-x64",
        "windows-arm64",
    }
    assert "secrets." not in text
    publish_action = "pypa/gh-action-pypi-publish@"
    publishers = [
        n
        for n, job in jobs.items()
        if any(
            s.get("uses", "").startswith(publish_action) for s in job.get("steps", [])
        )
    ]
    assert publishers == ["publish"]
    publish = jobs["publish"]
    assert publish["needs"] == "wheels"
    assert publish["if"] == "startsWith(github.ref, 'refs/tags/py-v')"
    assert publish["environment"]["name"] == "pypi"
    assert publish["permissions"]["id-token"] == "write"
    assert all(
        "id-token" not in job.get("permissions", {})
        for n, job in jobs.items()
        if n != "publish"
    )
    on = workflow.get("on", workflow.get(True))
    assert on["push"]["tags"] == ["py-v*"]
    assert "workflow_dispatch" in on


def test_docs_updated() -> None:
    """Given docs/python.md, then it names the compiled module and the call-overhead note."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    assert "pyrmathdimensional._native_pyo3" in text
    assert "## Call overhead: ctypes and pyo3" in text
