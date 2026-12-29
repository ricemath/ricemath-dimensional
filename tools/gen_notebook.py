"""Build the first-steps notebook from trusted repository Markdown, using only Python's library."""

import argparse
import ast
import contextlib
import hashlib
import io
import json
import sys
from pathlib import Path
from types import FunctionType

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "notebooks/first_steps.md"
NOTEBOOK = ROOT / "notebooks/first_steps.ipynb"


def cells_from_markdown(text: str) -> list[dict]:
    """Split paragraphs around Python fences into stable, identified cells."""
    cells = []
    lines = []
    kind = "markdown"
    for line in text.splitlines(keepends=True):
        if line.strip() == ("```python" if kind == "markdown" else "```"):
            append_cell(cells, kind, "".join(lines))
            lines = []
            kind = "code" if kind == "markdown" else "markdown"
        else:
            lines.append(line)
    if kind == "code":
        message = "unclosed Python fence"
        raise ValueError(message)
    append_cell(cells, kind, "".join(lines))
    return cells


def append_cell(cells: list[dict], kind: str, source: str) -> None:
    """Keep nonempty text with deterministic cell ids and source lines."""
    source = source.strip() + "\n"
    if not source.strip():
        return
    identity = f"{len(cells) + 1}:{kind}:{source}".encode()
    cell = {
        "cell_type": kind,
        "id": hashlib.sha256(identity).hexdigest()[:12],
        "metadata": {},
        "source": source.splitlines(keepends=True),
    }
    if kind == "code":
        cell.update(execution_count=None, outputs=[])
    cells.append(cell)


def run_cell(source: str, namespace: dict, label: str) -> list[dict]:
    """Capture stdout and the final expression of trusted code, omitting IPython magics."""
    code = "".join(line for line in source.splitlines(keepends=True) if not line.startswith("%"))
    tree = ast.parse(code, filename=label)
    expression = tree.body.pop() if tree.body and isinstance(tree.body[-1], ast.Expr) else None
    stream = io.StringIO()
    # A compiled module runs in this shared namespace. Only repository code is an input.
    with contextlib.redirect_stdout(stream):
        FunctionType(compile(tree, label, "exec"), namespace)()
        value = None
        if isinstance(expression, ast.Expr):
            final = ast.Expression(expression.value)
            value = FunctionType(compile(final, label, "eval"), namespace)()
    outputs = []
    if stream.getvalue():
        outputs.append({"output_type": "stream", "name": "stdout", "text": stream.getvalue()})
    if value is not None:
        outputs.append(
            {"output_type": "execute_result", "data": {"text/plain": repr(value)}, "metadata": {}}
        )
    return outputs


def execute(cells: list[dict]) -> dict:
    """Run all code cells in order in one fresh namespace and store text outputs."""
    namespace = {"__name__": "__main__"}
    count = 0
    for index, cell in enumerate(cells, 1):
        if cell["cell_type"] != "code":
            continue
        count += 1
        cell["execution_count"] = count
        cell["outputs"] = run_cell("".join(cell["source"]), namespace, f"cell {index}")
        for output in cell["outputs"]:
            if output["output_type"] == "execute_result":
                output["execution_count"] = count
    return namespace


def notebook_bytes(source: str) -> bytes:
    """Return canonical nbformat 4.5 JSON with executed, text-only results."""
    cells = cells_from_markdown(source)
    execute(cells)
    notebook = {
        "cells": cells,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }
    return (json.dumps(notebook, ensure_ascii=False, indent=2) + "\n").encode()


def main() -> int:
    """Generate the notebook, or check its bytes without writing it."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--output", type=Path, default=NOTEBOOK)
    args = parser.parse_args()
    expected = notebook_bytes(SOURCE.read_text(encoding="utf-8"))
    if args.check:
        if not args.output.exists() or args.output.read_bytes() != expected:
            print("first_steps.ipynb is stale; run tools/gen_notebook.py", file=sys.stderr)
            return 1
    else:
        args.output.write_bytes(expected)
    print("first_steps notebook: deterministic bytes OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
