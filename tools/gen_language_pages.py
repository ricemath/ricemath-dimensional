"""Write the function sections of the Fortran and COBOL pages from the sources of this repository.

The words come from docs/pages/functions.md, the call from the source of the language, and the
output of each example from a real run. Use `--write` to rewrite the block between the markers,
and `--verify` to run every example of the pages again and compare the output.
"""

import asyncio
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BEGIN = "<!-- functions:begin (made by tools/gen_language_pages.py) -->"
END = "<!-- functions:end -->"
HEADER = ROOT / "capi/include/ricemath_dimensional.h"
FORTRAN_SRC = ROOT / "fortran/src/ricemath_dimensional.f90"
LIB = ROOT / "target/release"
GROUPS_WITH_EXAMPLE = (
    "Flow",
    "Forces and motion",
    "Substance transfer and reaction",
    "Heat transfer",
    "Motion caused by heating",
)
SAMPLE = "2.0"
INPUTS_HEAD = (
    "- **Inputs:**\n\n| Name | Type | Unit | Meaning | Limits |\n| --- | --- | --- | --- | --- |"
)


def is_base(name: str) -> bool:
    """Name of a function (no method, no uncertain form)."""
    return "::" not in name and not name.endswith(("_u", "_propagate"))


def field(body: str, label: str) -> str:
    """Text of a bold-labelled field of a reference section."""
    match = re.search(rf"\*\*{label}:\*\*[ \t]*\n?(.*?)(?=\n\*\*|\Z)", body, re.DOTALL)
    return match[1].strip() if match else ""


def read_reference() -> list[dict]:
    """Read the functions of docs/pages/functions.md in page order."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    group = ""
    result = []
    for block in re.split(r"(?=^#{2,3} )", text, flags=re.MULTILINE):
        if block.startswith("## "):
            group = block[3:].split("\n", 1)[0].strip()
        elif block.startswith("### "):
            title, _, body = block.partition("\n")
            name = title[4:].strip()
            if not is_base(name):
                continue
            result.append(
                {
                    "name": name,
                    "group": group,
                    "words": field(body, "In plain words"),
                    "inputs": field(body, "Inputs"),
                    "result": field(body, "Result"),
                    "fails": field(body, "It fails when"),
                }
            )
    return result


def c_functions() -> dict[str, tuple[list[tuple[str, str]], str]]:
    """Map each C function name (without prefix) to its parameters (type, name)."""
    found = {}
    for ret, name, params in re.findall(
        r"^(\w+\s*\*?)\s*rm_dimensional_(\w+)\(([^)]*(?:\([^)]*\)[^)]*)*)\);",
        HEADER.read_text(),
        re.MULTILINE,
    ):
        if name.endswith("_f32"):
            continue
        items = []
        for raw in re.split(r",(?![^(]*\))", params):
            part = raw.strip()
            if part and part != "void":
                match = re.match(r"(.*?)(\w+)(\[.*\])?$", part.replace("(*out)", "*out"))
                if match:
                    items.append((match[1].strip(), match[2]))
        found[name] = (items, ret.strip())
    return found


def fortran_functions() -> dict[str, dict]:
    """Map each C name to the Fortran name and the declarations of the double form."""
    text = FORTRAN_SRC.read_text(encoding="utf-8").replace("&\n", " ")
    found = {}
    for match in re.finditer(
        r"function (\w+)\(([^)]*)\)\s*bind\(C, name=\"rm_dimensional_(\w+)\"\)(.*?)end function",
        text,
        re.DOTALL,
    ):
        fname, args, cname, body = match.groups()
        if cname.endswith("_f32"):
            continue
        decls = {}
        for line in body.splitlines():
            parts = re.match(r"\s*(.+?)\s*::\s*(\w+)", line)
            if parts and parts[2] != fname:
                decls[parts[2]] = parts[1]
        names = [a.strip() for a in args.split(",") if a.strip()]
        found[cname] = {
            "name": re.sub(r"_f64$", "", fname),
            "args": names,
            "decls": decls,
        }
    return found


def input_rows(inputs: str) -> list[tuple[str, str, str, str]]:
    """Split the bullets of the Inputs field into name, unit, meaning and limits."""
    rows = []
    for line in inputs.splitlines():
        match = re.match(r"- `(\w+)` \(([^)]*)\): (.*)$", line.strip())
        if match:
            meaning, _, limits = match[3].rstrip(".").partition("; ")
            rows.append((match[1], match[2], meaning, limits))
    return rows


def fortran_type(decl: str) -> str:
    """Short type text of a Fortran declaration."""
    return decl.split(",", maxsplit=1)[0].strip()


def cobol_type(ctype: str) -> str:
    """Map a C parameter type to the COBOL item and the passing mode."""
    base = ctype.replace("const ", "").strip()
    if "*" in base:
        return "BY REFERENCE"
    table = {
        "double": "BY VALUE COMP-2",
        "float": "BY VALUE COMP-1",
        "size_t": "BY VALUE BINARY-DOUBLE UNSIGNED",
        "int32_t": "BY VALUE BINARY-LONG",
        "int64_t": "BY VALUE BINARY-DOUBLE",
    }
    return table.get(base, "BY VALUE " + base)


def meaning_of(arg: str, rows: dict) -> tuple:
    """Row of an input, or a plain row for a length, a count or an output."""
    if arg in rows:
        return rows[arg]
    if arg.endswith("_len"):
        return (arg, "", f"number of entries of `{arg[:-4]}`", "0 or greater")
    if arg.endswith("_count") or arg == "text_len":
        return (arg, "", "number of entries or characters written", "set by the call")
    return (arg, "", "value that the call writes or reads; see the result", "")


def errors_text(language: str) -> str:
    """Return the error lines that all functions of a language share."""
    if language == "fortran":
        return (
            "  - Status 1 to 8: an input breaks its limit, "
            "or the result does not fit the number type. "
            "The status is the kind plus 256 times the position of the input. "
            "`detail%field` names the "
            "input. Correct it: give a value inside the limits.\n"
        )
    return (
        "  - Status other than 0: an input breaks its limit, or the result does not fit the number "
        "type. The status is the kind plus 256 times the position of the input. `RM-D-FIELD` names "
        "the input. Correct it: give a value inside the limits.\n"
    )


def scalar(cfun: tuple) -> bool:
    """Return True when the function takes only doubles and gives one double."""
    params = cfun[0]
    return (
        bool(params)
        and all(t in {"double", "double *", "rm_dimensional_error_detail *"} for t, _ in params)
        and params[-2][0] == "double *"
    )


def section_fortran(entry: dict, fort: dict) -> str:
    """One section of the Fortran page."""
    name = fort["name"]
    args = [a for a in fort["args"] if a != "detail"]
    rows = input_rows(entry["inputs"])
    out = [
        f"### `{name}`\n",
        f"**In plain words:** {entry['words']}\n",
        f"- **Call:** `status = {name}({', '.join(args)}[, detail])`",
        INPUTS_HEAD,
    ]
    by_name = {r[0]: r for r in rows}
    for arg in args:
        decl = fort["decls"].get(arg, "")
        kind = fortran_type(decl)
        if arg == "out":
            continue
        row = meaning_of(arg, by_name)
        out.append(f"| `{arg}` | `{kind}` | {row[1]} | {row[2]} | {row[3]} |")
    result_decl = fortran_type(fort["decls"].get("out", "integer"))
    out.extend(
        (
            (
                f"\n- **Result:** `out`, `{result_decl}`: {entry['result']} "
                "The function returns the "
                "status code; 0 is `rm_ok`. For a generic name of a number, "
                "the single-precision form "
                "has the same arguments with `real(c_float)`."
            ),
            "- **Errors:**\n" + errors_text("fortran") + f"  - {entry['fails']}",
        )
    )
    return "\n".join(out) + "\n"


def section_cobol(entry: dict, cfun: tuple) -> str:
    """One section of the COBOL page."""
    name = entry["name"]
    params, _ = cfun
    rows = {r[0]: r for r in input_rows(entry["inputs"])}
    shown = [p for p in params if p[1] != "detail"]
    call = " ".join(
        f"{' '.join(cobol_type(t).split(' ')[:2])} {n.upper().replace('_', '-')}"
        if cobol_type(t).startswith("BY VALUE")
        else f"BY REFERENCE {n.upper().replace('_', '-')}"
        for t, n in shown
    )
    out = [
        f"### `{name}`\n",
        f"**In plain words:** {entry['words']}\n",
        (
            f'- **Call:** `CALL "rm_dimensional_{name}" USING {call} BY REFERENCE RM-DETAIL '
            "RETURNING STATUS-CODE`"
        ),
        INPUTS_HEAD,
    ]
    for ctype, arg in shown:
        if arg == "out" and scalar(cfun):
            continue
        row = meaning_of(arg, rows)
        shown_type = cobol_type(ctype).replace("BY VALUE ", "").replace("BY REFERENCE", "reference")
        out.append(f"| `{arg}` | `{shown_type}` | {row[1]} | {row[2]} | {row[3]} |")
    out.extend(
        (
            f"\n- **Result:** {entry['result']} The call returns the status code in `STATUS-CODE`; "
            "0 is success. The `f32` form is `rm_dimensional_"
            + name
            + "_f32` with `COMP-1` items.",
            "- **Errors:**\n" + errors_text("cobol") + f"  - {entry['fails']}",
        )
    )
    return "\n".join(out) + "\n"


def example_fortran(names: list[tuple[str, int]]) -> str:
    """Return a program that calls each function of a group with the sample value."""
    lines = [
        "program group_example",
        "  use, intrinsic :: iso_c_binding",
        "  use ricemath_dimensional",
        "  implicit none",
        "  real(c_double) :: out",
        "  integer(c_int32_t) :: status",
    ]
    for name, argc in names:
        values = ", ".join(f"{SAMPLE}_c_double" for _ in range(argc))
        lines += [
            f"  status = {name}({values}, out)",
            f"  print '(a,i0,a,g0)', '{name} status ', status, ' value ', out",
        ]
    lines.append("end program group_example")
    return "\n".join(lines) + "\n"


def example_cobol(names: list[tuple[str, int]]) -> str:
    """Return a program that calls each function of a group with the sample value."""
    lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. GROUPEX.",
        "DATA DIVISION.",
        "WORKING-STORAGE SECTION.",
        "COPY RMCODES.",
        "COPY RMDETAIL.",
        f"01 SAMPLE-D            COMP-2 VALUE {SAMPLE}.",
        "01 OUT-D               COMP-2.",
        "01 STATUS-CODE         BINARY-LONG.",
        "PROCEDURE DIVISION.",
    ]
    for name, argc in names:
        values = " ".join("BY VALUE SAMPLE-D" for _ in range(argc))
        lines += [
            f'    CALL "rm_dimensional_{name}" USING {values}',
            "        BY REFERENCE OUT-D BY REFERENCE RM-DETAIL RETURNING STATUS-CODE",
            f'    DISPLAY "{name} status " STATUS-CODE " value " OUT-D',
        ]
    lines.append("    STOP RUN.")
    return "\n".join(lines) + "\n"


async def run_program(cmd: list[str], cwd: str, env: dict[str, str]) -> str:
    """Run a program and return its output; stop when it fails."""
    process = await asyncio.create_subprocess_exec(
        *cmd,
        cwd=cwd,
        env=env or None,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await process.communicate()
    if process.returncode:
        message = f"{cmd[0]} failed: {stderr.decode().strip()}"
        raise ValueError(message)
    return stdout.decode()


def run_example(language: str, source: str) -> str:
    """Build and run an example against the C library; return its output."""
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp) / ("p.f90" if language == "fortran" else "p.cob")
        exe = Path(tmp) / "p"
        src.write_text(source, encoding="utf-8")
        if language == "fortran":
            cmd = [
                "gfortran",
                "-J",
                tmp,
                str(FORTRAN_SRC),
                str(src),
                "-o",
                str(exe),
                f"-L{LIB}",
                "-lricemath_dimensional_capi",
                "-lm",
            ]
        else:
            cmd = [
                "cobc",
                "-x",
                "-free",
                "-I",
                str(ROOT / "cobol/copy"),
                "-o",
                str(exe),
                str(src),
                str(LIB / "libricemath_dimensional_capi.a"),
                "-fstatic-call",
                "-ldl",
                "-lpthread",
                "-lm",
            ]
        asyncio.run(run_program(cmd, tmp, {}))
        stdout = asyncio.run(run_program([str(exe)], tmp, {"LD_LIBRARY_PATH": str(LIB)}))
        return "\n".join(line.rstrip() for line in stdout.splitlines()) + "\n"


def build(language: str) -> str:
    """Build the block of function sections for a language."""
    reference = read_reference()
    cfuns = c_functions()
    fort = fortran_functions() if language == "fortran" else {}
    present = [e for e in reference if e["name"] in (fort if language == "fortran" else cfuns)]
    absent = [e["name"] for e in reference if e not in present]
    parts = [
        BEGIN,
        "",
        "## Functions",
        "",
        (
            "This page has a section for each function of the page of functions. The words after "
            "**In plain words** are the same as there. Each call returns the status code."
        ),
    ]
    if language == "fortran":
        parts.append(
            "The Fortran name of `rank` is `matrix_rank`, and the Fortran name of `find` is "
            "`find_number`."
        )
    parts.append("")
    if absent:
        parts += ["Not in this language: " + ", ".join(f"`{n}`" for n in absent) + ".", ""]
    group = ""
    for entry in present:
        if entry["group"] != group:
            if group in GROUPS_WITH_EXAMPLE:
                parts.append(example_block(language, group, present))
            group = entry["group"]
            parts += [f"**{group}**", ""]
        cfun = cfuns[entry["name"]]
        parts.append(
            section_fortran(entry, fort[entry["name"]])
            if language == "fortran"
            else section_cobol(entry, cfun)
        )
    if group in GROUPS_WITH_EXAMPLE:
        parts.append(example_block(language, group, present))
    parts.append(END)
    return "\n".join(parts) + "\n"


def group_calls(language: str, group: str, present: list[dict]) -> list[tuple[str, int]]:
    """Return the scalar functions of a group with their number of inputs."""
    cfuns = c_functions()
    fort = fortran_functions() if language == "fortran" else {}
    calls = []
    for entry in present:
        if entry["group"] == group and scalar(cfuns[entry["name"]]):
            count = len(cfuns[entry["name"]][0]) - 2
            calls.append(
                (fort[entry["name"]]["name"] if language == "fortran" else entry["name"], count)
            )
    return calls


def example_block(language: str, group: str, present: list[dict]) -> str:
    """Return the example of a group with its real output."""
    calls = group_calls(language, group, present)
    source = (example_fortran if language == "fortran" else example_cobol)(calls)
    output = run_example(language, source)
    fence = "fortran" if language == "fortran" else "cobol"
    return (
        f'**Example for the group "{group}":** every call has the sample value {SAMPLE} for '
        f"each input.\n\n```{fence}\n{source}```\n\nOutput:\n\n```text\n{output}```\n"
    )


def page_path(language: str) -> Path:
    """Return the page of a language."""
    return ROOT / ("fortran/README.md" if language == "fortran" else "cobol/README.md")


def main() -> int:
    """Rewrite or verify the block."""
    mode = sys.argv[1] if len(sys.argv) > 1 else "--verify"
    status = 0
    for language in ("fortran", "cobol"):
        path = page_path(language)
        text = path.read_text(encoding="utf-8")
        block = build(language)
        if mode == "--write":
            if BEGIN in text:
                text = re.sub(
                    re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n",
                    lambda _, new=block: new,
                    text,
                    flags=re.DOTALL,
                )
            else:
                marker = (
                    "\n## Measured inputs"
                    if language == "fortran"
                    else "\n## Functions with arrays"
                )
                text = text.replace(marker, "\n" + block + marker, 1)
            path.write_text(text, encoding="utf-8")
        elif block not in text:
            print(
                f"{path.relative_to(ROOT)}: the function block differs from the sources",
                file=sys.stderr,
            )
            status = 1
    return status


if __name__ == "__main__":
    sys.exit(main())
