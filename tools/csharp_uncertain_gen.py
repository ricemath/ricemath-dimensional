#!/usr/bin/env python3
"""Writes csharp/src/Native.Uncertain.cs and csharp/src/Dimensional.Uncertain.cs.

The names and the input order come from csharp/src/Native.Scalars.cs (the double
functions), so the overloads follow the plain methods. Run it from the repository root.
"""
import re
import sys

PLAIN = re.compile(r"rm_dimensional_(\w+?)\(((?:double \w+, )+)double\* result")


def pascal(snake):
    return "".join(p[0].upper() + p[1:] for p in snake.split("_"))


def main():
    src = open("csharp/src/Native.Scalars.cs", encoding="utf-8").read()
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
        native.append(
            "    [LibraryImport(Library)] internal static partial int rm_dimensional_%s_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);" % fn
        )
        params = ", ".join("Measured " + x for x in names)
        vals = ", ".join(x + ".Value" for x in names)
        devs = ", ".join(x + ".StdDev" for x in names)
        quoted = ", ".join('"%s"' % x for x in names)
        if i:
            dim.append("")
        dim += [
            "    private static readonly string[] %sNames = [%s];" % (p, quoted),
            "",
            "    /// <summary>Calculates the %s number with a measured number for each input.</summary>" % fn.replace("_", " "),
            "    public static Uncertain %s(%s) =>" % (p, params),
            "        %sPropagate([%s], [%s]);" % (p, vals, devs),
            "",
            "    /// <summary>Calculates the %s number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>" % fn.replace("_", " "),
            "    public static Uncertain %sPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)" % p,
            "    {",
            "        Uncertain.CheckLengths(%d, values, stdDevs, correlation);" % n,
            "        double value;",
            "        double stdDev;",
            "        int note;",
            "        double* grad = stackalloc double[%d];" % n,
            "        ErrorDetail det = default;",
            "        fixed (double* pv = values, ps = stdDevs, pc = correlation)",
            "        {",
            "            Native.Check(Native.rm_dimensional_%s_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);" % fn,
            "        }",
            "",
            "        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, %d), %sNames);" % (n, p),
            "    }",
        ]
    native.append("}")
    dim.append("}")
    open("csharp/src/Native.Uncertain.cs", "w", encoding="utf-8").write("\n".join(native) + "\n")
    open("csharp/src/Dimensional.Uncertain.cs", "w", encoding="utf-8").write("\n".join(dim) + "\n")
    print(len(funcs), "functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
