"""Replay trusted notebook cells with the gate package and compare all stored text."""

import argparse
import ast
import builtins
import json
import math
import re
import sys
from pathlib import Path
from types import ModuleType, SimpleNamespace

from gen_notebook import NOTEBOOK, ROOT, SOURCE, cells_from_markdown, execute, run_cell

NUMBER = re.compile(r"(?<![\w.])[-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?(?![\w.])")


def text_agrees(stored: str, actual: str) -> bool:
    """Require identical words and numeric values within 1e-12 relative, with exact zero."""
    if NUMBER.sub("<number>", stored) != NUMBER.sub("<number>", actual):
        return False
    expected = NUMBER.findall(stored)
    found = NUMBER.findall(actual)
    return len(expected) == len(found) and all(
        math.isclose(float(a), float(b), rel_tol=1e-12, abs_tol=0.0)
        for a, b in zip(expected, found, strict=True)
    )


def output_text(output: dict) -> str:
    """Accept only stdout or a plain-text final expression; reject hidden images and errors."""
    if output.get("output_type") == "stream" and output.get("name") == "stdout":
        text = output["text"]
    elif output.get("output_type") == "execute_result" and set(output["data"]) == {"text/plain"}:
        text = output["data"]["text/plain"]
    else:
        message = "expected a stdout or text/plain output"
        raise ValueError(message)
    return text if isinstance(text, str) else "".join(text)


def compare_cell(stored: dict, actual: dict, index: int) -> None:
    """Name the cell and output on a mismatch, including extra or missing outputs."""
    label = f"cell {index} ({stored['id']})"
    if stored["execution_count"] != actual["execution_count"]:
        message = f"{label}: execution count differs"
        raise ValueError(message)
    if len(stored["outputs"]) != len(actual["outputs"]):
        message = f"{label}: output count differs"
        raise ValueError(message)
    pairs = zip(stored["outputs"], actual["outputs"], strict=True)
    for number, (left, right) in enumerate(pairs, 1):
        if left["output_type"] != right["output_type"] or not text_agrees(
            output_text(left), output_text(right)
        ):
            message = (
                f"{label}: output {number} differs: {output_text(left)!r} != {output_text(right)!r}"
            )
            raise ValueError(message)


def guide_results(namespace: dict) -> None:
    """Compare six results with numbers read from the flow and heat guide examples."""
    guide = ROOT / "docs/guide"
    flow = (guide / "reynolds-mach-and-flow-numbers.md").read_text(encoding="utf-8")
    heat = (guide / "heat-transfer-and-convection-numbers.md").read_text(encoding="utf-8")

    def number(text: str, pattern: str) -> float:
        match = re.search(pattern, text)
        if match is None:
            message = f"guide example changed: {pattern}"
            raise ValueError(message)
        return float(match[1])

    reynolds = number(flow, r"re - ([\d.]+)")
    speed = number(flow, r"let speed = ([\d.]+)")
    sound = number(flow, r"let sound_speed = ([\d.]+)")
    expected = {
        "re": reynolds,
        "re_kinematic": reynolds,
        "ma": speed / sound,
        "nu": number(heat, r"nusselt\([^\n]+\?\.to_bits\(\), ([\d.]+)_f64"),
        "bi": number(heat, r"biot\([^\n]+\?\.to_bits\(\), ([\d.]+)_f64"),
        "gr": number(heat, r"gr.to_bits\(\), \(([-\d.]+)_f64"),
    }
    for name, value in expected.items():
        if not math.isclose(namespace[name], value, rel_tol=1e-12, abs_tol=0.0):
            message = f"guide result {name}: {namespace[name]} != {value}"
            raise ValueError(message)


def check(path: Path) -> None:
    """Execute the notebook once and validate every stored output and six guide results."""
    notebook = json.loads(path.read_text(encoding="utf-8"))
    assert (notebook["nbformat"], notebook["nbformat_minor"]) == (4, 5)
    assert notebook["metadata"]["kernelspec"]["name"] == "python3"
    cells = notebook["cells"]
    assert 12 <= len(cells) <= 20
    assert len({cell["id"] for cell in cells}) == len(cells)
    replayed = json.loads(json.dumps(cells))
    namespace = execute(replayed)
    for index, (stored, actual) in enumerate(zip(cells, replayed, strict=True), 1):
        if stored["cell_type"] == "code":
            compare_cell(stored, actual, index)
    guide_results(namespace)
    print("first_steps notebook: all stored text and 6 guide results agree")


def self_test() -> None:
    """Exercise capture, shared state, numeric boundaries and optional dependency presence."""
    namespace = {"__name__": "__main__"}
    assert run_cell("%pip ignored\nx = 4\nprint(x)\nx + 1\n", namespace, "cell 1") == [
        {"output_type": "stream", "name": "stdout", "text": "4\n"},
        {"output_type": "execute_result", "data": {"text/plain": "5"}, "metadata": {}},
    ]
    assert run_cell("x += 1\nx\n", namespace, "cell 2")[0]["data"]["text/plain"] == "5"
    assert text_agrees("value=1.0e-8\n", "value=1.0000000000005e-8\n")
    assert not text_agrees("value=1.0", "value=1.000000000002")
    assert not text_agrees("0", "1e-99")
    assert not text_agrees("value=1", "wrong=1")
    assert not text_agrees("1", "-1")
    assert not text_agrees("nan", "1")
    optional_import_cases()
    print("notebook runner self-test: all cases passed")


def optional_import_cases() -> None:
    """Verify that a silent optional import produces the same bytes with either outcome."""
    table = next(
        cell
        for cell in cells_from_markdown(SOURCE.read_text(encoding="utf-8"))
        if cell["cell_type"] == "code" and "import matplotlib" in "".join(cell["source"])
    )
    tree = ast.parse("".join(table["source"]))
    source = ast.unparse(next(node for node in tree.body if isinstance(node, ast.Try)))
    axes = SimpleNamespace(plot=lambda *_: None, set=lambda **_: None)
    module = ModuleType("matplotlib")
    module.__dict__["pyplot"] = SimpleNamespace(subplots=lambda: (None, axes), close=lambda _: None)
    for present in (False, True):

        def optional_import(name: str, *args: object, available: bool = present) -> ModuleType:
            del args
            if not available:
                raise ImportError(name)
            return module

        namespace = {
            "__builtins__": {**vars(builtins), "__import__": optional_import},
            "speeds": [1.0, 2.0, 3.0],
            "reynolds_values": [4.0, 8.0, 12.0],
        }
        assert not run_cell(source, namespace, "optional plot")


def main() -> int:
    """Check the notebook or run fast runner checks without importing the native library."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--notebook", type=Path, default=NOTEBOOK)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    try:
        if args.self_test:
            self_test()
        else:
            check(args.notebook)
    except (AssertionError, KeyError, TypeError, ValueError) as error:
        print(f"notebook check failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
