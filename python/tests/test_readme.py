"""Checks of python/README.md, the package page on PyPI, and of its metadata."""

import re
import runpy
import tomllib
from pathlib import Path

import pyrmathdimensional as dim
import pytest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
PAIR = re.compile(
    r"```python\n((?:(?!```).)*)```\n\nOutput:\n\n```text\n((?:(?!```).)*)```",
    re.DOTALL,
)
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")


def public_functions() -> list[str]:
    """Return the public function names of the package, without the `_f32` suffix."""
    names = [n for n in dim.__all__ if n.islower() and not n.startswith("_")]
    names = [
        n for n in names if not n.endswith(("_ratio", "_i64"))
    ]  # see `Number types`
    return sorted({n.removesuffix("_f32") for n in names})


def function_sections() -> dict[str, str]:
    """Return the text of each `### ` section, keyed by its function name."""
    text = README.split("\n## Functions\n", 1)[1].split("\n## Errors\n", 1)[0]
    return {
        block.split("\n", 1)[0].strip("`"): block
        for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]
    }


def test_every_example_prints_the_output_block_after_it(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given each Python block with an output block, when it runs, then it prints that output."""
    pairs = PAIR.findall(README)
    assert len(pairs) > len(public_functions())
    for number, (code, output) in enumerate(pairs):
        program = tmp_path / f"example_{number}.py"
        program.write_text(code, encoding="utf-8")
        runpy.run_path(str(program))
        assert capsys.readouterr().out == output, code


def test_every_python_block_runs(tmp_path: Path) -> None:
    """Given the Python blocks of the page, when each runs, then none raises an error."""
    blocks = re.findall(r"```python\n(.*?)```", README, re.DOTALL)
    assert len(blocks) > len(PAIR.findall(README))
    for number, code in enumerate(blocks):
        program = tmp_path / f"block_{number}.py"
        program.write_text(code, encoding="utf-8")
        runpy.run_path(str(program))


def test_sections_are_in_order() -> None:
    """Given the README, then its title and sections are in the order of the page."""
    assert README.startswith("# pyrmathdimensional\n\n**Languages:**")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Uncertain inputs",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathdimensional" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_each_function_has_its_own_complete_section() -> None:
    """Given `__all__`, then each function has a section with every field of the form."""
    sections = function_sections()
    assert sorted(sections) == public_functions()
    index = README.split("\n### ", 1)[0]
    for name, section in sections.items():
        for label in FIELDS:
            assert f"- **{label}:**" in section, (name, label)
        assert f"[`{name}`](#{name})" in index, name
    for name in dim.__all__:
        if name.endswith("_f32"):
            assert f"`{name}`" in sections[name.removesuffix("_f32")], name


def test_pyproject_metadata() -> None:
    """Given python/pyproject.toml, then it uses the README file and has plain metadata."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    urls = project["urls"]
    assert {
        "Homepage",
        "Documentation",
        "Repository",
        "Issues",
        "Changelog",
    } <= urls.keys()
    assert urls["Repository"] == "https://github.com/ricemath/ricemath-dimensional"
    assert urls["Issues"].endswith("/ricemath-dimensional/issues")


def test_links_are_absolute_and_text_is_for_users() -> None:
    """Given the README, then PyPI can resolve each link and no repository work text occurs."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    assert links
    anchors = set(re.findall(r"^### `(\w+)`", README, re.MULTILINE))
    for link in links:
        assert link.startswith(("https://", "#")), link
        if link.startswith("#"):
            assert link[1:] in anchors, link
    for text in ("factory-progress", "dev-0", "path/to/", "ctypes", "pyo3"):
        assert text not in README
    assert "https://justanyone.com" in README


def test_install_document() -> None:
    """Given docs/python.md, then Install has the pip command and a build from source."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    install = text.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathdimensional" in install
    assert "maturin build --release --locked" in install
    assert "not published" not in text
    assert "not yet published" not in text
