"""Checks of python/README.md, the package page on PyPI, and of its metadata."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

import pyrmathdimensional as dim

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")


def test_example_prints_the_output_block(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given the first Python block, when it runs, then it prints the block after it."""
    found = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", README, re.DOTALL)
    assert found, "README has no Python block with an output block"
    code, output = found.groups()
    program = tmp_path / "readme_example.py"
    program.write_text(code, encoding="utf-8")
    runpy.run_path(str(program))
    assert capsys.readouterr().out == output


def test_sections_are_in_order() -> None:
    """Given the README, then its title and sections are in the order of the page."""
    assert README.startswith("# pyrmathdimensional\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathdimensional" in README


def test_every_public_function_is_named() -> None:
    """Given `__all__`, then the README names each function, or its form without `_f32`."""
    functions = [n for n in dim.__all__ if n.islower() and not n.startswith("_")]
    missing = [n for n in functions if f"`{n.removesuffix('_f32')}`" not in README]
    assert not missing, missing


def test_pyproject_points_to_the_readme() -> None:
    """Given python/pyproject.toml, then it uses the README file and has the four links."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= project["urls"].keys()


def test_links_are_absolute_and_text_is_for_users() -> None:
    """Given the README, then PyPI can resolve each link and no repository work text occurs."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    assert links
    assert all(link.startswith("https://") for link in links), links
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README


def test_install_document() -> None:
    """Given docs/python.md, then Install has the pip command and a build from source."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    install = text.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathdimensional" in install
    assert "maturin build --release --locked" in install
    assert "not published" not in text
    assert "not yet published" not in text
