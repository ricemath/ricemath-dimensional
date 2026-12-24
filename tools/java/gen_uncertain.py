#!/usr/bin/env python3
"""Writes the uncertainty overloads of java/.../Dimensional.java from the C header.

Reads the double-precision _u declarations of capi/include/ricemath_dimensional_uncertain.h for the
names and the input order, and writes one region between two marker lines at the end of the class.
Standard library only. Run from the repository root; running it twice gives the same file.
"""
import re
import sys

HEADER = "capi/include/ricemath_dimensional_uncertain.h"
TARGET = "java/src/main/java/com/ricemath/dimensional/Dimensional.java"
BEGIN = "  // ---- generated uncertainty overloads: begin ----"
END = "  // ---- generated uncertainty overloads: end ----"


def camel(snake):
    parts = snake.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def functions(text):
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


def render(name, inputs):
    method = camel(name)
    n = len(inputs)
    args = ", ".join("Measured " + camel(i) for i in inputs)
    names = ", ".join(camel(i) for i in inputs)
    doc = ", ".join(camel(i) for i in inputs)
    out = []
    out.append("  /**")
    out.append("   * Propagates the uncertainty of the inputs of {@link #%s} through it." % method)
    out.append("   * The inputs are independent. Inputs are in the order of the plain call: %s." % doc)
    out.append("   *")
    for i in inputs:
        out.append("   * @param %s the measured input" % camel(i))
    out.append("   * @return the value, the standard deviation, the gradient and the notes")
    out.append("   * @throws DimensionalException when an input breaks its rule or the C library rejects the call")
    out.append("   */")
    out.append("  public static UncertainResult %s(%s) {" % (method, args))
    out.append("    return %sPropagate(" % method)
    out.append("        Uncertain.values(%s), Uncertain.stdDevs(%s), null);" % (names, names))
    out.append("  }")
    out.append("")
    out.append("  /**")
    out.append("   * Propagates uncertainty through {@link #%s} with arrays and a correlation matrix." % method)
    out.append("   *")
    out.append("   * @param value the %d values in plain order" % n)
    out.append("   * @param stdDev the %d standard deviations in plain order" % n)
    out.append("   * @param corr null for independent inputs, else a symmetric %d by %d correlation matrix" % (n, n))
    out.append("   * @return the value, the standard deviation, the gradient and the notes")
    out.append("   * @throws DimensionalException when an input breaks its rule or the C library rejects the call")
    out.append("   */")
    out.append("  public static UncertainResult %sPropagate(" % method)
    out.append("      double[] value, double[] stdDev, double[][] corr) {")
    out.append('    return Uncertain.propagate("rm_dimensional_%s_propagate", %d, value, stdDev, corr);' % (name, n))
    out.append("  }")
    out.append("")
    return out


def main():
    with open(HEADER, encoding="utf-8") as f:
        funcs = functions(f.read())
    with open(TARGET, encoding="utf-8") as f:
        source = f.read()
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
    with open(TARGET, "w", encoding="utf-8") as f:
        f.write(source)
    print("wrote %d functions" % len(funcs))
    return 0


if __name__ == "__main__":
    sys.exit(main())
