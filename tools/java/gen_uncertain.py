"""Writes the uncertainty overloads of java/.../Dimensional.java from the C header.

Reads the double-precision _u declarations of capi/include/ricemath_dimensional_uncertain.h for the
names and the input order, and writes one region between two marker lines at the end of the class.
Standard library only. Run from the repository root; running it twice gives the same file.
"""
import re
import sys
from pathlib import Path

HEADER = "capi/include/ricemath_dimensional_uncertain.h"
TARGET = "java/src/main/java/com/ricemath/dimensional/Dimensional.java"
BEGIN = "  // ---- generated uncertainty overloads: begin ----"
END = "  // ---- generated uncertainty overloads: end ----"
THROWS = (
    "   * @throws DimensionalException when an input breaks its rule "
    "or the C library rejects the call"
)


def camel(snake: str) -> str:
    """Return the lower camel case form of a snake case name."""
    parts = snake.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def functions(text: str) -> list[tuple[str, list[str]]]:
    """Return the name and the input names of each double precision _u declaration."""
    pattern = re.compile(r"^int32_t rm_dimensional_([a-z0-9_]+)_u\(([^)]*)\);", re.MULTILINE)
    found = []
    for m in pattern.finditer(text):
        name = m.group(1)
        if name.endswith("_f32"):
            continue
        params = [p.strip() for p in m.group(2).split(",")]
        inputs = [p.split()[-1] for p in params if p.startswith("rm_measured ")]
        found.append((name, inputs))
    return found


def render(name: str, inputs: list[str]) -> list[str]:
    """Return the source lines of the two overloads of one function."""
    method = camel(name)
    n = len(inputs)
    args = ", ".join("Measured " + camel(i) for i in inputs)
    names = ", ".join(camel(i) for i in inputs)
    out = [
        "  /**",
        (f"   * Propagates the uncertainty of the inputs of {{@link #{method}}}"
        " through it."),
        f"   * The inputs are independent. Inputs are in the order of the plain call: {names}.",
        "   *",
    ]
    out.extend(f"   * @param {camel(i)} the measured input" for i in inputs)
    out += [
        "   * @return the value, the standard deviation, the gradient and the notes",
        THROWS,
        "   */",
        f"  public static UncertainResult {method}({args}) {{",
        f"    return {method}Propagate(",
        f"        Uncertain.values({names}), Uncertain.stdDevs({names}), null);",
        "  }",
        "",
        "  /**",
        (f"   * Propagates uncertainty through {{@link #{method}}} with arrays"
        " and a correlation matrix."),
        "   *",
        f"   * @param value the {n} values in plain order",
        f"   * @param stdDev the {n} standard deviations in plain order",
        ("   * @param corr null for independent inputs, else a symmetric "
        f"{n} by {n} correlation matrix"),
        "   * @return the value, the standard deviation, the gradient and the notes",
        THROWS,
        "   */",
        f"  public static UncertainResult {method}Propagate(",
        "      double[] value, double[] stdDev, double[][] corr) {",
        (f'    return Uncertain.propagate("rm_dimensional_{name}_propagate", {n},'
        " value, stdDev, corr);"),
        "  }",
        "",
    ]
    return out


def main() -> int:
    """Rewrite the generated region of the target file."""
    funcs = functions(Path(HEADER).read_text(encoding="utf-8"))
    source = Path(TARGET).read_text(encoding="utf-8")
    region = [BEGIN]
    for name, inputs in funcs:
        region.extend(render(name, inputs))
    region.append(END)
    block = "\n".join(region) + "\n"
    if BEGIN in source:
        head = source[: source.index(BEGIN)]
        tail = source[source.index(END) + len(END) + 1 :]
        source = head + block + tail
    else:
        cut = source.rstrip().rfind("}")
        source = source[:cut].rstrip("\n") + "\n\n" + block + "}\n"
    Path(TARGET).write_text(source, encoding="utf-8")
    print(f"wrote {len(funcs)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
