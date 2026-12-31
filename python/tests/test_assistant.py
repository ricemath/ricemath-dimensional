"""Given the installed package, its assistant.json equals docs/assistant/functions.json."""

import importlib.resources
import json
from pathlib import Path

import pyrmathdimensional as dim

DOCS = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_holds_assistant_json() -> None:
    """Given the package, assistant.json opens through importlib.resources and lists functions."""
    text = importlib.resources.files("pyrmathdimensional").joinpath("assistant.json")
    data = json.loads(text.read_text(encoding="utf-8"))
    assert data["library"] == "pyrmathdimensional"
    assert {e["function"] for e in data["functions"]} >= {"reynolds", "rank"}
    assert all(hasattr(dim, e["function"]) for e in data["functions"])


def test_package_copy_equals_docs() -> None:
    """Given the repository, the copy in the package has the bytes of the docs file."""
    package = importlib.resources.files("pyrmathdimensional").joinpath("assistant.json")
    if DOCS.is_file():  # the wheel test has no docs folder
        assert package.read_bytes() == DOCS.read_bytes()
