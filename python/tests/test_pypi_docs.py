"""Checks of the three documents that the PyPI sidebar of the package links."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-dimensional/blob/main/"
DOCS = {
    "Install": "docs/python-install.md",
    "Wheels": "docs/python-wheels.md",
    "Python notes": "docs/python-notes.md",
}
BLOCKS = [
    pytest.param(code, id=f"{path}-{number}")
    for path in (DOCS["Install"], DOCS["Python notes"])
    for number, code in enumerate(
        re.findall(r"^```python\n(.*?)^```", (ROOT / path).read_text("utf-8"), re.M | re.S)
    )
]


@pytest.mark.parametrize("path", DOCS.values())
def test_document_has_a_title_and_good_links(path: str) -> None:
    """Given a document, then it has a title, good relative links and only text for users."""
    document = ROOT / path
    text = document.read_text(encoding="utf-8")
    assert text.startswith("# ")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        if not link.startswith(("https://", "#")):
            assert (document.parent / link.split("#")[0]).is_file(), link
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text


def test_project_urls_and_readme_link_the_documents() -> None:
    """Given the package metadata and README, then both link the three documents."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text("utf-8"))["project"]
    readme = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for key, path in DOCS.items():
        assert project["urls"][key] == BASE + path
        assert f"({BASE + path})" in readme
    assert project["urls"]["Changelog"] == BASE + "CHANGELOG.md"


def test_documents_have_python_blocks() -> None:
    """Given the two documents with examples, then the block search finds them."""
    for path in (DOCS["Install"], DOCS["Python notes"]):
        assert any(str(block.id).startswith(path) for block in BLOCKS), path


@pytest.mark.parametrize("code", BLOCKS)
def test_python_block_runs(code: str, tmp_path: Path) -> None:
    """Given a Python block, when it runs, then it raises no error."""
    if code.startswith("# not run\n"):
        pytest.skip("the block is marked as not run")
    program = tmp_path / "block.py"
    program.write_text(code, encoding="utf-8")
    runpy.run_path(str(program))
