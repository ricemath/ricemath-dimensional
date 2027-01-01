"""Write the Swift wrapper functions, the list of missing functions and the page table.

The input is the C headers, the hand-written file Structure.swift and docs/pages/functions.md.
Use `--check` to compare the written files with the text that this tool would write,
without changing a file.
"""

import importlib
import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
ROOT = Path(__file__).resolve().parents[1]
HEADERS = (
    ROOT / "capi/include/ricemath_dimensional.h",
    ROOT / "capi/include/ricemath_dimensional_uncertain.h",
)
SOURCES = ROOT / "swift/Sources/RiceMathDimensional"
OUT_SWIFT = SOURCES / "Generated.swift"
STRUCTURE = SOURCES / "Structure.swift"
OUT_TABLE = ROOT / "swift/tests/RiceMathDimensionalTests/ReplayTable.swift"
OUT_TSV = ROOT / "swift/not-in-this-package.tsv"
PAGE = ROOT / "swift/README.md"
BEGIN = "<!-- functions: begin (written by tools/gen_swift.py, do not edit) -->"
END = "<!-- functions: end -->"
PREFIX = "rm_dimensional_"
FIELDS = ("In plain words", "Inputs", "Result", "It fails when")
REASONS = {
    "note_text": "a note is a Swift value with a kind and the position of the input",
}
DECLARATION = re.compile(r"^(?:static inline )?[\w ]+?[ *](rm_dimensional_\w+)\((.*?)\)(?:;|$)")


def spell(name: str) -> str:
    """Return the lower camel case spelling made by the Kotlin generator."""
    return importlib.import_module("gen_kotlin").camel(name)


def md_sections() -> dict[str, dict[str, str]]:
    """Read the four fields of each function section of docs/pages/functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    result: dict[str, dict[str, str]] = {}
    for block in re.split(r"(?=^#{1,3} )", text, flags=re.MULTILINE):
        if not block.startswith("### "):
            continue
        title, _, body = block.partition("\n")
        fields = {}
        for label in FIELDS:
            match = re.search(
                rf"\*\*{label}:\*\*(.*?)(?=\n\*\*[A-Za-z ]+:\*\*|\Z)", body, re.DOTALL
            )
            if match:
                fields[label] = match[1].strip()
        result[title[4:].strip(" `")] = fields
    return result


@dataclass(frozen=True)
class Declaration:
    """One C function of the headers."""

    name: str
    params: tuple[tuple[str, str], ...]


def parse_headers() -> list[Declaration]:
    """Read every function declaration of the C headers."""
    found = []
    for path in HEADERS:
        for line in path.read_text(encoding="utf-8").splitlines():
            match = DECLARATION.match(line)
            if not match:
                continue
            params = []
            for part in filter(None, (p.strip() for p in match[2].split(","))):
                if part == "void":
                    continue
                split = re.match(r"(.*?)(\w+)$", part)
                if split is None:
                    continue
                kind, name = split.groups()
                params.append((kind.strip(), name))
            found.append(Declaration(match[1].removeprefix(PREFIX), tuple(params)))
    return found


def shape(decl: Declaration) -> tuple[str, list[str]] | None:
    """Return the form of a function that the generator writes, and its input names."""
    kinds = [kind for kind, _ in decl.params]
    names = [name for _, name in decl.params]
    inputs = kinds[:-2]
    form = None
    if decl.name.endswith("_propagate") and kinds[:3] == ["const double *"] * 3:
        return "propagate", names
    if decl.name.endswith("_f32_u") and kinds[0] == "rm_measured_f32":
        form = "measured_f32"
    elif decl.name.endswith("_u") and kinds[0] == "rm_measured":
        form = "measured"
    elif inputs and inputs[0] in {"double", "float"} and all(k == inputs[0] for k in inputs):
        tail = [f"{inputs[0]} *", "rm_dimensional_error_detail *"]
        form = inputs[0] if kinds[-2:] == tail else None
    return (form, names[:-2]) if form else None


def swift_params(names: list[str], kind: str) -> str:
    """Write the labelled Swift parameter list of a function."""
    return ", ".join(f"{spell(n)}: {kind}" for n in names)


def render_scalar(decl: Declaration, names: list[str], doc: str) -> str:
    """Write a function over `Double` or `Float` values."""
    kind = "Float" if decl.name.endswith("_f32") else "Double"
    bare = decl.name.removesuffix("_f32")
    args = ", ".join(spell(n) for n in names)
    zero = "0" if kind == "Float" else "0.0"
    return (
        f"{doc}public func {spell(bare)}({swift_params(names, kind)}) throws -> {kind} {{\n"
        f"    var out: {kind} = {zero}\n    var detail = Detail()\n"
        f"    try check({PREFIX}{decl.name}({args}, &out, &detail), detail)\n    return out\n}}\n"
    )


def render_measured(decl: Declaration, names: list[str], doc: str) -> str:
    """Write a function over measured values."""
    single = decl.name.endswith("_f32_u")
    kind, result = ("Measured", "MeasuredResult")
    if single:
        kind, result = "MeasuredFloat", "MeasuredResultFloat"
    out_type = "rm_measured_out_f32" if single else "rm_measured_out"
    bare = decl.name.removesuffix("_f32_u" if single else "_u")
    args = ", ".join(f"{spell(n)}.c" for n in names)
    return (
        f"{doc}public func {spell(bare)}({swift_params(names, kind)}) throws -> {result} {{\n"
        f"    var out = {out_type}()\n    var detail = Detail()\n"
        f"    try check({PREFIX}{decl.name}({args}, &out, &detail), detail)\n"
        f"    return {result}(out)\n}}\n"
    )


def render_propagate(decl: Declaration, count: int, doc: str) -> str:
    """Write a function that propagates standard deviations."""
    name = spell(decl.name)
    return (
        f"{doc}public func {name}(\n"
        "    values: [Double], stdDevs: [Double], correlation: [Double]? = nil\n"
        ") throws -> PropagationResult {\n"
        f"    try propagateCall(inputs: {count}, values: values, stdDevs: stdDevs,\n"
        "        correlation: correlation) { v, s, c, ov, os, on, og, d in\n"
        f"        {PREFIX}{decl.name}(v, s, c, ov, os, on, og, d)\n    }}\n}}\n"
    )


def plain_words(sections: dict[str, dict[str, str]], name: str) -> str:
    """Write the doc comment of a function from the shared page."""
    words = sections.get(name, {}).get("In plain words", "")
    return "".join(f"/// {line}\n" for line in words.splitlines() if line.strip())


def render_swift(decls: list[Declaration], sections: dict[str, dict[str, str]]) -> str:
    """Write the whole generated Swift file."""
    twin = {d.name: len(d.params) - 2 for d in decls}
    banner = (
        "// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.\n"
        "// Change the headers or the tool, then run the tool again.\n\n"
        "import CRiceMathDimensional\n"
    )
    out = [banner]
    for decl in decls:
        found = shape(decl)
        if not found:
            continue
        form, names = found
        base = re.sub(r"(_propagate|_f32_u|_u|_f32)$", "", decl.name)
        doc = plain_words(sections, base)
        if form == "propagate":
            out.append(render_propagate(decl, twin.get(base, len(names)), doc))
        elif form.startswith("measured"):
            out.append(render_measured(decl, names, doc))
        else:
            out.append(render_scalar(decl, names, doc))
    return "\n".join(out)


def render_table(decls: list[Declaration]) -> str:
    """Write the test file that maps each function name to a call with a list of numbers."""
    banner = (
        "// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.\n"
        "// Change the headers or the tool, then run the tool again.\n\n"
        "@testable import RiceMathDimensional\n"
    )
    out = [banner]
    for kind in ("Double", "Float"):
        table = f"[String: @Sendable ([{kind}]) throws -> {kind}]"
        out.append(f"let {kind.lower()}Functions: {table} = [")
        for decl in decls:
            found = shape(decl)
            if not found or found[0] != kind.lower():
                continue
            bare = decl.name.removesuffix("_f32")
            names = found[1]
            args = ", ".join(f"{spell(n)}: a[{i}]" for i, n in enumerate(names))
            body = f"try need(a, {len(names)}); return try {spell(bare)}({args})"
            out.append(f'    "{bare}": {{ a in {body} }},')
        out.append("]\n")
    return "\n".join(out)


def wrapper_text() -> str:
    """Read the text of the hand-written file of the wrapper."""
    return STRUCTURE.read_text(encoding="utf-8")


def render_tsv(decls: list[Declaration], generated: str) -> str:
    """Write the list of C functions that the Swift package does not call."""
    covered = generated + wrapper_text()
    rows = []
    for decl in decls:
        if f"{PREFIX}{decl.name}(" in covered:
            continue
        reason = ("the batch calls of this language come with its own task"
                  if decl.name.endswith("_batch") else
                  "the forms of this language come with its own task"
                  if decl.name.endswith(("_ratio", "_i64")) else REASONS.get(decl.name))
        if reason is None:
            message = f"no wrapper and no reason for {PREFIX}{decl.name}"
            raise SystemExit(message)
        rows.append(f"{PREFIX}{decl.name}\t{reason}\n")
    return "".join(rows)


def input_cell(fields: dict[str, str]) -> str:
    """Write the inputs with their units for the table."""
    cells = []
    for line in fields.get("Inputs", "").splitlines():
        match = re.match(r"- (`[^`]+`(?:, `[^`]+`)*) \(([^)]*)\)", line)
        if match:
            cells.append(f"{match[1]} ({match[2]})")
    return ", ".join(cells) if cells else "none"


def result_cell(fields: dict[str, str]) -> str:
    """Write the result with its unit for the table."""
    first = fields.get("Result", "").split(";")[0].strip().rstrip(".")
    return first.replace("|", "\\|") or "none"


def function_forms(decls: list[Declaration], swift_names: set[str], title: str) -> str:
    """Name the forms that share one row of the table."""
    names = {d.name for d in decls}
    forms = ["Double"]
    if f"{title}_f32" in names:
        forms.append("Float")
    if f"{title}_u" in names:
        forms.append("Measured, MeasuredFloat")
    if f"{title}_propagate" in names:
        forms.append("arrays and correlation")
    if title in swift_names and len(forms) == 1 and f"{title}_f32" not in names:
        return "one form"
    return ", ".join(forms)


def swift_function_names() -> set[str]:
    """Read the names of the hand-written public functions."""
    return set(re.findall(r"^public func (\w+)", wrapper_text(), re.MULTILINE))


def render_section(name: str, fields: dict[str, str], note: str = "") -> str:
    """Write one function section of the page."""
    out = [f"### {name}{note}"]
    for label in FIELDS:
        text = fields.get(label, "")
        out.append(f"**{label}:**\n\n{text}" if "\n" in text else f"**{label}:** {text}")
    return "\n\n".join(out) + "\n"


def render_block(decls: list[Declaration], generated: str) -> str:
    """Write the part of the page between the two marker comments."""
    sections = md_sections()
    hand = swift_function_names()
    gen_names = set(re.findall(r"^public func (\w+)", generated, re.MULTILINE))
    known = hand | gen_names
    rows = []
    shown = []
    missing = []
    for title, fields in sections.items():
        if "::" in title or title.endswith("_u"):
            continue
        if spell(title) not in known:
            missing.append(title)
            continue
        shown.append(render_section(spell(title), fields))
        measured = sections.get(f"{title}_u")
        if measured:
            note = f" (call `{spell(title)}` with `Measured` inputs)"
            shown.append(render_section(f"{title}_u", measured, note))
        forms = function_forms(decls, hand, title)
        cells = (f"`{spell(title)}`", input_cell(fields), result_cell(fields), forms)
        rows.append("| " + " | ".join(cells) + " |")
    out = ["## Function table", "", "| Function | Inputs with units | Result with unit | Forms |"]
    out += ["| --- | --- | --- | --- |", *rows, ""]
    out += ["## Functions that Swift does not have", "", "| C function | Reason |"]
    out += ["| --- | --- |"]
    for line in render_tsv(decls, generated).splitlines():
        name, reason = line.split("\t")
        out.append(f"| `{name}` | {reason} |")
    out += ["", "## Functions", "", *shown]
    if missing:
        out.append("Not in this language: " + ", ".join(missing) + "\n")
    return "\n".join(out)


def splice(page: str, block: str) -> str:
    """Put the block between the markers of the page."""
    head, _, rest = page.partition(BEGIN)
    tail = rest.partition(END)[2]
    return f"{head}{BEGIN}\n{block}\n{END}{tail}"


def outputs() -> dict[Path, str]:
    """Return the text of each file that this tool writes."""
    decls = parse_headers()
    generated = render_swift(decls, md_sections())
    page = PAGE.read_text(encoding="utf-8")
    return {
        OUT_SWIFT: generated,
        OUT_TABLE: render_table(decls),
        OUT_TSV: render_tsv(decls, generated),
        PAGE: splice(page, render_block(decls, generated)),
    }


def differs(path: Path, text: str) -> bool:
    """Return True when the file does not hold the text."""
    return (path.read_text(encoding="utf-8") if path.exists() else "") != text


def main(argv: list[str]) -> int:
    """Write the files, or with `--check` compare them and return 1 on a difference."""
    changed = [(path, text) for path, text in outputs().items() if differs(path, text)]
    if "--check" in argv:
        for path, _ in changed:
            message = f"{path.relative_to(ROOT)} differs from the output of tools/gen_swift.py"
            print(message, file=sys.stderr)
        return int(bool(changed))
    for path, text in changed:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
