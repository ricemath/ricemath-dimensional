"""Given the example, its output equals the block of docs/python.md, which equals the C block."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_dimensional as dim

ROOT = Path(__file__).resolve().parents[2]
BLOCK = r"<!-- expected output of {} -->\n```text\n(.*?)```"


def block(document: str, program: str) -> str:
    """Give the text block after the marker of a program in a document."""
    found = re.search(
        BLOCK.format(re.escape(program)), (ROOT / document).read_text("utf-8"), re.DOTALL
    )
    assert found, f"{document} has no block for {program}"
    return found.group(1)


def test_example_output_equals_documents() -> None:
    """Given the example run, the output equals the Python block and the C block."""
    run = subprocess.run(
        [sys.executable, "-B", "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        check=True,
        text=True,
        timeout=30,
    )
    python_block = block("docs/python.md", "python/examples/example.py")
    assert python_block.strip()
    assert run.stdout == python_block
    assert python_block == block("docs/c-api.md", "capi/examples/example.c")


def test_api_table_names_every_export() -> None:
    """Given docs/python.md, its API section names every name of `__all__`."""
    text = (ROOT / "docs/python.md").read_text("utf-8")
    missing = [name for name in dim.__all__ if f"`{name}`" not in text]
    assert not missing, f"names missing from docs/python.md: {missing}"


def test_document_has_sections() -> None:
    """Given docs/python.md, it has the sections of the plan."""
    text = (ROOT / "docs/python.md").read_text("utf-8")
    for title in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"\n## {title}\n" in text
