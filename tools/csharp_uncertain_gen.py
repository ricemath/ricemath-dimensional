"""Writes csharp/src/Native.Uncertain.cs and csharp/src/Dimensional.Uncertain.cs.

The names and the input order come from csharp/src/Native.Scalars.cs (the double
functions), so the overloads follow the plain methods. Run it from the repository root.
"""

import re
import sys
from pathlib import Path

PLAIN = re.compile(r"rm_dimensional_(\w+?)\(((?:double \w+, )+)double\* result")


def pascal(snake: str) -> str:
    """Return the snake_case name in PascalCase."""
    return "".join(p[0].upper() + p[1:] for p in snake.split("_"))


def main() -> int:
    """Write the generated C# files and the README sections."""
    src = Path("csharp/src/Native.Scalars.cs").read_text(encoding="utf-8")
    funcs = []
    for line in src.splitlines():
        m = PLAIN.search(line)
        if m and not m.group(1).endswith("_f32"):
            names = [p.split(" ")[1] for p in m.group(2).rstrip(", ").split(", ")]
            funcs.append((m.group(1), names))
    native = [
        "using System.Runtime.InteropServices;",
        "",
        "namespace RiceMath.Dimensional;",
        "",
        "internal static unsafe partial class Native",
        "{",
    ]
    dim = [
        "namespace RiceMath.Dimensional;",
        "",
        "public static unsafe partial class Dimensional",
        "{",
    ]
    for i, (fn, names) in enumerate(funcs):
        n = len(names)
        p = pascal(fn)
        words = fn.replace("_", " ")
        native.append(
            "    [LibraryImport(Library)] internal static partial int "
            f"rm_dimensional_{fn}_propagate("
            "double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, "
            "int* outNote, double* outGrad, ErrorDetail* detail);"
        )
        params = ", ".join("Measured " + x for x in names)
        vals = ", ".join(x + ".Value" for x in names)
        devs = ", ".join(x + ".StdDev" for x in names)
        quoted = ", ".join(f'"{x}"' for x in names)
        if i:
            dim.append("")
        dim += [
            f"    private static readonly string[] {p}Names = [{quoted}];",
            "",
            (
                f"    /// <summary>Calculates the {words} number with a measured number "
                "for each input.</summary>"
            ),
            f"    public static Uncertain {p}({params}) =>",
            f"        {p}Propagate([{vals}], [{devs}]);",
            "",
            (
                f"    /// <summary>Calculates the {words} number from spans of values and "
                "standard deviations, "
                "with an optional correlation matrix (row by row, "
                "empty for independent inputs).</summary>"
            ),
            (
                f"    public static Uncertain {p}Propagate(ReadOnlySpan<double> values, "
                "ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)"
            ),
            "    {",
            f"        Uncertain.CheckLengths({n}, values, stdDevs, correlation);",
            "        double value;",
            "        double stdDev;",
            "        int note;",
            f"        double* grad = stackalloc double[{n}];",
            "        ErrorDetail det = default;",
            "        fixed (double* pv = values, ps = stdDevs, pc = correlation)",
            "        {",
            (
                f"            Native.Check(Native.rm_dimensional_{fn}_propagate("
                "pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);"
            ),
            "        }",
            "",
            (
                "        return Uncertain.Make(value, stdDev, note, "
                f"new ReadOnlySpan<double>(grad, {n}), {p}Names);"
            ),
            "    }",
        ]
    native.append("}")
    dim.append("}")
    Path("csharp/src/Native.Uncertain.cs").write_text("\n".join(native) + "\n", encoding="utf-8")
    Path("csharp/src/Dimensional.Uncertain.cs").write_text("\n".join(dim) + "\n", encoding="utf-8")
    readme_sections(funcs)
    print(len(funcs), "functions")
    return 0


def plain_words(shared: str, heading: str) -> str:
    """Return the text after 'In plain words:' of one section of docs/pages/functions.md."""
    pattern = rf"^### {re.escape(heading)}\n\n\*\*In plain words:\*\* (.+)$"
    m = re.search(pattern, shared, re.MULTILINE)
    if not m:
        raise SystemExit("no section for " + heading)
    return m.group(1)


def readme_sections(funcs: list[tuple[str, list[str]]]) -> None:
    """Rewrites the part of csharp/README.md between the propagate markers."""
    shared = Path("docs/pages/functions.md").read_text(encoding="utf-8")
    begin = "<!-- propagate-sections begin (tools/csharp_uncertain_gen.py) -->"
    end = "<!-- propagate-sections end -->"
    out = [begin, ""]
    for fn, names in funcs:
        out += [
            f"### {pascal(fn)}Propagate",
            "",
            f"**In plain words:** {plain_words(shared, fn + '_propagate')}",
            "",
            (
                f"**Inputs:** `values` and `stdDevs` hold {len(names)} numbers in the order of "
                f"`{pascal(fn)}`; `correlation` is empty or holds {len(names) ** 2} numbers, "
                "row by row."
            ),
            "",
            "**Result:** An `Uncertain` record.",
            "",
            (
                "**It fails when:** The plain call fails, a standard deviation or the matrix "
                "breaks a rule, "
                "or the output is unavailable. C# throws `DimensionalException`."
            ),
            "",
        ]
    us = ", ".join(fn + "_u" for fn, _ in funcs)
    out += [
        "Not in this language: " + us,
        "",
        (
            "In C# the call with `Measured` inputs has the name of the plain method, "
            "so a `_u` name does not exist."
        ),
        "",
        end,
    ]
    readme = Path("csharp/README.md")
    text = readme.read_text(encoding="utf-8")
    a = text.index(begin)
    b = text.index(end) + len(end)
    readme.write_text(text[:a] + "\n".join(out) + text[b:], encoding="utf-8")


if __name__ == "__main__":
    sys.exit(main())
