"""Write the Kotlin wrapper, its list of missing functions and the function part of the page.

The input is the Java package, the C headers and docs/pages/functions.md. Use `--check` to
compare the written files with the text that this tool would write, without changing a file.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
JAVA = ROOT / "java/src/main/java/com/ricemath/dimensional/Dimensional.java"
HEADERS = (
    ROOT / "capi/include/ricemath_dimensional.h",
    ROOT / "capi/include/ricemath_dimensional_uncertain.h",
)
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
OUT_KT = ROOT / "kotlin/src/main/kotlin/com/ricemath/dimensional/kotlin/Functions.kt"
OUT_TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- functions: begin (written by tools/gen_kotlin.py, do not edit) -->"
END = "<!-- functions: end -->"
PREFIX = "rm_dimensional_"

TYPES = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "long": "Long",
    "boolean": "Boolean",
    "String": "String",
    "double[]": "DoubleArray",
    "int[]": "IntArray",
    "long[]": "LongArray",
    "float[]": "FloatArray",
    "Rational[]": "Array<Rational>",
    "double[][]": "Array<DoubleArray>",
    "long[][]": "Array<LongArray>",
    "Dimension[]": "Array<Dimension>",
    "Rational[][]": "Array<Array<Rational>>",
    "UncertainResult": "UncertainValue",
}
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "when", "object", "typealias", "interface"}
REASONS = {
    "error_kind": "the package turns each status code into DimensionalException with a kind",
    "error_kind_name": "the package turns each status code into DimensionalException with a kind",
    "note_text": "a note is a Warning value with a kind and the position of the input",
}
NO_F32_U = "Java has no single precision call with measured inputs; use the double call"
NO_CALL = "the Java package has no call for this function"
HEADER_TEXT = """// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
// Each function calls the Java class Dimensional; no calculation is done here.
@file:Suppress("unused")

package com.ricemath.dimensional.kotlin

import com.ricemath.dimensional.Dimensional as J
"""
FIELDS = ("In plain words", "Inputs", "Result", "It fails when")


@dataclass(frozen=True)
class Method:
    """One public static method of the Java class."""

    doc: str
    ret: str
    name: str
    params: tuple[tuple[str, str], ...]


def camel(snake: str) -> str:
    """Return the lower camel case spelling of a snake case name."""
    head, *tail = snake.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in tail)


def snake(name: str) -> str:
    """Return the snake case spelling of a camel case name."""
    return re.sub(r"([A-Z])", lambda m: "_" + m[1].lower(), name)


def parse_java(text: str) -> list[Method]:
    """Read the documented public static methods of the Java class."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*)\*/\s*(?:@\w+\([^)]*\)\s*)*"
        r"public static ([\w\[\]]+) (\w+)\(([^)]*)\)\s*\{",
        re.DOTALL,
    )
    methods = []
    for doc, ret, name, raw in pattern.findall(text):
        params = []
        for part in filter(None, (p.strip() for p in raw.split(","))):
            kind, pname = part.rsplit(" ", 1)
            params.append((kind.strip(), pname))
        methods.append(Method(doc, ret, name, tuple(params)))
    return methods


def kdoc(doc: str) -> str:
    """Turn a Javadoc body into a KDoc block."""
    lines = []
    for raw in doc.splitlines():
        line = re.sub(r"^\s*\*? ?", "", raw).rstrip()
        line = re.sub(r"\{@link #?([\w.]+)\}", r"[\1]", line)
        line = re.sub(r"\{@code ([^}]*)\}", r"`\1`", line)
        line = line.replace("<p>", "").replace("</p>", "")
        lines.append(line)
    while lines and not lines[0]:
        lines.pop(0)
    while lines and not lines[-1]:
        lines.pop()
    return "/**\n" + "\n".join((" * " + x).rstrip() for x in lines) + "\n */"


def kotlin_type(java: str) -> str:
    """Map a Java type name to its Kotlin name."""
    return TYPES.get(java, java)


def render_params(method: Method) -> str:
    """Write the Kotlin parameter list with the default for a correlation matrix."""
    parts = []
    for kind, pname in method.params:
        label = f"`{pname}`" if pname in KEYWORDS else pname
        text = f"{label}: {kotlin_type(kind)}"
        parts.append(text + "? = null" if pname == "corr" else text)
    return ", ".join(parts)


def render_function(method: Method) -> str:
    """Write one Kotlin function that calls the Java method."""
    args = ", ".join(f"`{p}`" if p in KEYWORDS else p for _, p in method.params)
    tail = ".toUncertainValue()" if method.ret == "UncertainResult" else ""
    head = f"fun {method.name}({render_params(method)}): {kotlin_type(method.ret)} ="
    return f"{kdoc(method.doc)}\n{head}\n    J.{method.name}({args}){tail}\n"


def render_kotlin(methods: list[Method]) -> str:
    """Write the whole generated Kotlin file."""
    return HEADER_TEXT + "\n" + "\n".join(render_function(m) for m in methods)


def header_names() -> list[str]:
    """Read the function names of the C headers."""
    names: list[str] = []
    pattern = re.compile(r"^[a-z_0-9 ]*?[ *](rm_dimensional_\w+)\(", re.MULTILINE)
    for path in HEADERS:
        names.extend(pattern.findall(path.read_text(encoding="utf-8")))
    return names


def forms_of(methods: list[Method]) -> dict[str, set[str]]:
    """Map each wrapper name to the Kotlin types of the first parameter of its forms."""
    forms: dict[str, set[str]] = {}
    for m in methods:
        kinds = {kotlin_type(kind) for kind, _ in m.params} or {"none"}
        if any("float" in kind for kind, _ in m.params):
            kinds.add("Float")
        forms.setdefault(m.name, set()).update(kinds)
    return forms


def reason_missing(bare: str, forms: dict[str, set[str]]) -> str | None:
    """Return why the wrapper lacks a C function, or None when the wrapper has it."""
    if bare.endswith("_batch"):
        return "the batch calls of this language come with its own task"
    if bare.endswith(("_ratio", "_i64")):
        return "the forms of this language come with its own task"
    if bare.endswith("_f32_u"):
        return NO_F32_U
    if bare.endswith("_u"):
        found = "Measured" in forms.get(camel(bare[:-2]), set())
    elif bare.endswith("_f32"):
        found = "Float" in forms.get(camel(bare[:-4]), set())
    else:
        found = camel(bare) in forms
    return None if found else REASONS.get(bare, NO_CALL)


def render_tsv(methods: list[Method]) -> str:
    """Write the list of C functions that the Kotlin package does not have."""
    forms = forms_of(methods)
    rows = []
    for name in header_names():
        reason = reason_missing(name.removeprefix(PREFIX), forms)
        if reason:
            rows.append(f"{name}\t{reason}\n")
    return "".join(rows)


def doc_lines(doc: str, tag: str) -> list[tuple[str, str]]:
    """Read the `@param` or `@return` lines of a Javadoc body as name and text."""
    found = []
    for raw in doc.splitlines():
        line = re.sub(r"^\s*\*? ?", "", raw).strip()
        match = re.match(rf"@{tag} (\w+) (.*)" if tag == "param" else r"@return () ?(.*)", line)
        if match:
            found.append((match[1], match[2]))
    return found


def input_cell(doc: str) -> str:
    """Write the inputs with their units for the table."""
    parts = []
    for name, text in doc_lines(doc, "param"):
        unit = re.search(r"\(([^()]+)\)\.?$", text)
        parts.append(f"{name} ({unit[1]})" if unit else name)
    return ", ".join(parts) if parts else "none"


def form_label(method: Method) -> str:
    """Name the form of a method for the table."""
    if method.name.endswith("Propagate"):
        return "arrays and correlation"
    return kotlin_type(method.params[0][0]) if method.params else "one form"


def table_rows(methods: list[Method]) -> list[str]:
    """Write one table row for each function name; the other forms share the row."""
    names = list(dict.fromkeys(m.name for m in methods))
    rows = []
    for name in names:
        if name.endswith("Propagate") and name.removesuffix("Propagate") in names:
            continue
        group = [m for m in methods if m.name in {name, name + "Propagate"}]
        first = group[0]
        shown = {form_label(m) for m in group}
        result = " ".join(t for _, t in doc_lines(first.doc, "return")).rstrip(".")
        cells = (f"`{name}`", input_cell(first.doc), result, ", ".join(sorted(shown)))
        rows.append("| " + " | ".join(c.replace("|", "\\|") for c in cells) + " |")
    return rows


def md_sections() -> dict[str, dict[str, str]]:
    """Read the four fields of each function section of docs/pages/functions.md."""
    text = FUNCTIONS_MD.read_text(encoding="utf-8")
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


def render_section(name: str, fields: dict[str, str]) -> str:
    """Write one function section of the page."""
    out = [f"### {name}"]
    for label in FIELDS:
        text = fields.get(label, "")
        out.append(f"**{label}:**\n\n{text}" if "\n" in text else f"**{label}:** {text}")
    return "\n\n".join(out) + "\n"


def render_block(methods: list[Method]) -> str:
    """Write the part of the page between the two marker comments."""
    forms = forms_of(methods)
    sections = md_sections()
    out = ["## Function table", ""]
    out.append("| Function | Inputs with units | Result with unit | Forms |")
    out += ["| --- | --- | --- | --- |", *table_rows(methods), ""]
    out += ["## Functions that Kotlin does not have", ""]
    out += ["| C function | Reason |", "| --- | --- |"]
    for line in render_tsv(methods).splitlines():
        name, reason = line.split("\t")
        out.append(f"| `{name}` | {reason} |")
    out += ["", "## Functions", ""]
    missing = []
    for title, fields in sections.items():
        if "::" in title:
            continue
        if camel(title) in forms:
            out.append(render_section(camel(title), fields))
        else:
            missing.append(title)
    if missing:
        out.append("Not in this language: " + ", ".join(missing) + "\n")
    return "\n".join(out)


def splice(page: str, block: str) -> str:
    """Put the block between the markers of the page."""
    head, _, rest = page.partition(BEGIN)
    if not rest:
        head = page.rstrip("\n") + "\n\n"
        tail = ""
    else:
        tail = rest.partition(END)[2]
    return f"{head}{BEGIN}\n{block}\n{END}{tail}"


def outputs() -> dict[Path, str]:
    """Return the text of each file that this tool writes."""
    methods = parse_java(JAVA.read_text(encoding="utf-8"))
    page = PAGE.read_text(encoding="utf-8")
    return {
        OUT_KT: render_kotlin(methods),
        OUT_TSV: render_tsv(methods),
        PAGE: splice(page, render_block(methods)),
    }


def main(argv: list[str]) -> int:
    """Write the files, or with `--check` compare them and return 1 on a difference."""
    check = "--check" in argv
    status = 0
    for path, text in outputs().items():
        current = path.read_text(encoding="utf-8") if path.exists() else ""
        if current == text:
            continue
        if check:
            message = f"{path.relative_to(ROOT)} differs from the output of tools/gen_kotlin.py"
            print(message, file=sys.stderr)
            status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
