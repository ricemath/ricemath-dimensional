using System.Globalization;
using System.Reflection;

namespace RiceMath.Dimensional.Tests;

// Given the repository's test files, when the replay runs, then each result agrees with the file
// at the tolerance of the other bindings.
internal static class ReplayTest
{
    private static readonly List<string> Failures = [];
    private static int rows;
    private static int skipped;

    internal static string Run(string root)
    {
        string dir = Path.Combine(root, "tests", "fixtures");
        Floats(dir, "values.tsv", false);
        Floats(dir, "values_f32.tsv", true);
        Exact(dir);
        Check.That(Failures.Count == 0, string.Join("\n", Failures));
        Check.That(rows > 1000, "too few rows replayed: " + rows);
        return rows + " rows agree, " + skipped + " buffer-size rows skipped";
    }

    private static void Fail(string file, string function, string args, string why)
    {
        if (Failures.Count < 20)
        {
            Failures.Add(file + " " + function + "(" + args + "): " + why);
        }
    }

    private static string ErrorName(DimensionalException x) =>
        x.Kind == ErrorKind.NoValue ? "NoValue" : "InvalidInput:" + x.Field;

    private static void Floats(string dir, string file, bool single)
    {
        foreach (string line in File.ReadAllLines(Path.Combine(dir, file)))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            string[] a = c[1].Split(',');
            string error = c[2];
            Type type = single ? typeof(float) : typeof(double);
            MethodInfo? m = Check.Method(c[0], [.. a.Select(_ => type)]);
            if (m is null)
            {
                Fail(file, c[0], c[1], "no method");
                continue;
            }

            object[] values = [.. a.Select(x => single ? (object)(float)Check.Number(x) : Check.Number(x))];
            rows++;
            try
            {
                double y = Convert.ToDouble(m.Invoke(null, values), CultureInfo.InvariantCulture);
                if (error != "-")
                {
                    Fail(file, c[0], c[1], "expected error " + error);
                    continue;
                }

                double o = double.Parse(c[3], CultureInfo.InvariantCulture);
                double scale = double.Parse(c[4], CultureInfo.InvariantCulture);
                double k = double.Parse(c[5], CultureInfo.InvariantCulture);
                double eps = single ? Math.Pow(2, -23) : Math.Pow(2, -52);
                double tiny = single ? 1.17549435E-38 : 2.2250738585072014E-308;
                if (!(Math.Abs(y - o) <= k * ((eps * scale) + tiny)))
                {
                    Fail(file, c[0], c[1], "value " + y.ToString("R", CultureInfo.InvariantCulture) + " differs from " + o.ToString("R", CultureInfo.InvariantCulture));
                }
            }
            catch (TargetInvocationException e) when (e.InnerException is DimensionalException x)
            {
                string got = ErrorName(x);
                if (got != error)
                {
                    Fail(file, c[0], c[1], "error " + got + " but the file has " + error);
                }
            }
        }
    }

    private static string Text(string function, string text)
    {
        string[] p = text.Split(',');
        switch (function)
        {
            case "rank":
                return Dimensional.Rank(Check.Variables(p, int.Parse(p[0]))).ToString(CultureInfo.InvariantCulture);
            case "product_dimension":
                {
                    int n = int.Parse(p[0]);
                    long[] exponents = [.. p.Skip(1 + (7 * n)).Select(long.Parse)];
                    return Check.Join(Dimensional.ProductDimension(Check.Variables(p, n), exponents).ToArray());
                }

            case "nullspace_basis":
                {
                    long[][] r = Dimensional.NullspaceBasis(Check.Variables(p, int.Parse(p[0])));
                    return r.Length + string.Concat(r.Select(row => "," + Check.Join(row)));
                }

            case "default_repeating":
                {
                    int[] r = Dimensional.DefaultRepeating(Check.Variables(p, int.Parse(p[0])));
                    return r.Length + string.Concat(r.Select(x => "," + x));
                }

            case "pi_groups":
                {
                    int n = int.Parse(p[0]);
                    int count = int.Parse(p[1 + (7 * n)]);
                    int[] repeating = [.. p.Skip(2 + (7 * n)).Take(count).Select(int.Parse)];
                    Rational[][] g = Dimensional.PiGroups(Check.Variables(p, n), repeating);
                    return g.Length + string.Concat(g.SelectMany(row => row).Select(r => "," + r));
                }

            case "format_dimension":
                return Dimensional.FormatDimension(Dimension.FromArray([.. p.Take(7).Select(int.Parse)]));
            case "parse_dimension":
                return Check.Join(Dimensional.ParseDimension(text).ToArray());
            case "find":
                return Dimensional.Find(text).Function;
            case "catalog":
                {
                    NamedNumber n = Dimensional.Catalog(int.Parse(text));
                    string f = string.Join(";", n.Factors.Select(x => x.Name + ":" + x.Exponent + ":" + Check.Join(x.Dimension.ToArray())));
                    return n.Symbol + "|" + n.Name + "|" + n.Function + "|" + n.Definition + "|" + n.Denominator + "|" + f;
                }

            default:
                throw new InvalidOperationException("unknown function " + function);
        }
    }

    private static void Exact(string dir)
    {
        foreach (string line in File.ReadAllLines(Path.Combine(dir, "exact.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            string error = c[2];
            if (error is "InvalidInput:out" or "InvalidInput:buf")
            {
                // The binding sizes the output itself, so a caller cannot give a short buffer.
                skipped++;
                continue;
            }

            rows++;
            try
            {
                string got = Text(c[0], c[1]);
                if (error != "-")
                {
                    Fail("exact.tsv", c[0], c[1], "expected error " + error);
                }
                else if (got != c[3])
                {
                    Fail("exact.tsv", c[0], c[1], "got " + got + " but the file has " + c[3]);
                }
            }
            catch (DimensionalException x)
            {
                string got = ErrorName(x);
                if (got != error)
                {
                    Fail("exact.tsv", c[0], c[1], "error " + got + " but the file has " + error);
                }
            }
        }
    }
}
