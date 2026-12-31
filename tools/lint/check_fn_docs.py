"""Require rustdoc sections on public functions using only the standard library.

Run from any directory with ``python3 -I tools/lint/check_fn_docs.py``.
This source check covers explicit public functions and methods, including const
functions; restricted visibility and implicit trait methods are not pub fn items.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SECTIONS = ("# Usage", "# Examples", "# See also")
NON_CODE = re.compile(
    r'//[^\n]*|/\*|(?:br|r)(\#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)
PUBLIC_FN = re.compile(
    r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)\b",
)


def mask_non_code(text: str) -> str:
    """Blank comments and literals without moving source offsets or line numbers."""
    parts = []
    position = 0
    while match := NON_CODE.search(text, position):
        end = match.end()
        if match.group() == "/*":
            depth = 1
            for marker in re.finditer(r"/\*|\*/", text[end:]):
                depth += 1 if marker.group() == "/*" else -1
                if not depth:
                    end += marker.end()
                    break
            else:
                end = len(text)
        parts.extend(
            (text[position : match.start()], re.sub(r"[^\n]", " ", text[match.start() : end]))
        )
        position = end
    return "".join((*parts, text[position:]))


def doc_sections(lines: list[str], code_lines: list[str], index: int) -> set[str]:
    """Read the attached /// block across attributes, ignoring fenced examples."""
    docs = []
    depth = 0
    for original, code in reversed(list(zip(lines[:index], code_lines[:index], strict=True))):
        stripped = original.strip()
        if stripped.startswith("///") and not stripped.startswith("////") and depth == 0:
            docs.append(stripped[3:].strip())
            continue
        depth += code.count("]") - code.count("[")
        if depth or code.lstrip().startswith("#[") or not stripped:
            continue
        break
    sections = set()
    fence = ""
    for line in reversed(docs):
        if line.startswith(("```", "~~~")):
            marker = line[:3]
            fence = "" if fence == marker else marker
        elif not fence:
            sections.add(line)
    return sections


def returns_result(signature: str) -> bool:
    """Check the direct return type, excluding generic bounds and parameters."""
    # Find the parameter list outside generic bounds, which may contain Fn(...).
    angle = 0
    start = 0
    for index, char in enumerate(signature):
        if char == "<":
            angle += 1
        elif char == ">" and angle and signature[index - 1] != "-":
            angle -= 1
        elif char == "(" and not angle:
            start = index
            break
    depth = 0
    for end in range(start, len(signature)):
        char = signature[end]
        depth += (char == "(") - (char == ")")
        if not depth:
            result = signature[end + 1 :]
            return re.match(r"\s*->\s*(?:(?:\w+)\s*::\s*)*Result\s*<", result) is not None
    return False


def check_source(text: str) -> list[tuple[int, str, list[str]]]:
    """Return line, name and missing headings for each undocumented public function."""
    code = mask_non_code(text)
    lines, code_lines = text.splitlines(), code.splitlines()
    errors = []
    for match in PUBLIC_FN.finditer(code):
        index = code.count("\n", 0, match.start())
        present = doc_sections(lines, code_lines, index)
        required = (*SECTIONS, "# Errors") if returns_result(code[match.end() :]) else SECTIONS
        missing = [section for section in required if section not in present]
        if missing:
            errors.append((index + 1, match[1], missing))
    return errors


def main() -> int:
    """Check src/**/*.rs and print actionable diagnostics; return 1 on any failure."""
    failures = 0
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit documentation from their plain function.
        if path.parent.name == "generated":
            continue
        for line, name, missing in check_source(path.read_text(encoding="utf-8")):
            print(f'{path.relative_to(ROOT)}:{line}: {name}: missing {", ".join(missing)}')
            failures += 1
    if not failures:
        print("check_fn_docs: all public functions have the required rustdoc sections")
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(main())
