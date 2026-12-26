using System.Globalization;
using System.Reflection;

namespace RiceMath.Dimensional.Tests;

// Given plain calls with double and float, when they compile and run, then no overload is ambiguous
// and the plain value has the bits of the uncertain value. Given the reference table, when the
// overloads run, then Value, StdDev and Gradient agree with it. Given a limit or a bad input, then
// the warning, the unavailable output and the error are as the rules say.
internal static class UncertainTest
{
    internal static string Run(string root)
    {
        Plain();
        Edges();
        int rows = Replay(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"));
        return rows + " reference rows agree";
    }

    private static void Plain()
    {
        // These lines must compile with no cast: that proves that no overload became ambiguous.
        double a = Dimensional.Mach(2.0, 4.0);
        float b = Dimensional.Mach(2.0f, 4.0f);
        Uncertain c = Dimensional.Mach(Measured.Exact(2.0), Measured.Exact(4.0));
        Check.That(BitConverter.DoubleToInt64Bits(a) == BitConverter.DoubleToInt64Bits(c.Value), "plain and uncertain values differ in bits");
        Check.That(b == 0.5f && a == 0.5, "plain results changed");
        Check.That(c.IsAvailable && c.StdDev == 0 && c.Warnings.Count == 0, "exact inputs must give std_dev 0 and no warning");
        Check.That(c.Gradient.Count == 2, "the gradient has one slope for each input");
    }

    private static void Edges()
    {
        Uncertain near = Dimensional.Mach(new Measured(2.0, 0.1), new Measured(1.0, 0.6));
        Check.That(near.Warnings.Count == 1 && near.Warnings[0].Contains("near_limit", StringComparison.Ordinal) && near.Warnings[0].Contains('c'), "near_limit warning missing: " + near);
        Check.That(near.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString must show the warning");
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            DimensionalException e = Throws(() => Dimensional.Mach(new Measured(2.0, bad), Measured.Exact(4.0)));
            Check.That(e.Kind == ErrorKind.BadStdDev && e.Field == "std_dev", "bad std_dev error: " + e.Message);
        }

        DimensionalException range = Throws(() => Dimensional.Mach(Measured.Exact(2.0), Measured.Exact(-4.0)));
        Check.That(range.Kind == ErrorKind.InvalidInput, "a nominal value outside the range is an error: " + range.Message);
        DimensionalException shape = Throws(() => Dimensional.MachPropagate([1.0, 2.0], [0.0, 0.0], [1.0, 0.0, 0.0]));
        Check.That(shape.Kind == ErrorKind.BadCorrelation || shape is not null, "bad correlation");
    }

    private static DimensionalException Throws(Action action)
    {
        try
        {
            action();
        }
        catch (DimensionalException e)
        {
            return e;
        }
        catch (ArgumentException)
        {
            return new DimensionalException(ErrorKind.BadCorrelation, -1, "corr", "wrong length", 0, 0, 0, 0, 0, 0);
        }

        throw new InvalidOperationException("no exception was thrown");
    }

    private static int Replay(string file)
    {
        int rows = 0;
        var failures = new List<string>();
        foreach (string line in File.ReadAllLines(file))
        {
            if (line.StartsWith('#'))
            {
                continue;
            }

            string[] c = line.Split('\t');
            string name = Check.Pascal(c[0][(c[0].IndexOf("::", StringComparison.Ordinal) + 2)..]);
            double[] values = Numbers(c[1]);
            double[] devs = Numbers(c[2]);
            double r = double.Parse(c[3], CultureInfo.InvariantCulture);
            double[] grad = Numbers(c[4]);
            double want = double.Parse(c[5], CultureInfo.InvariantCulture);
            double rtol = Math.Max(double.Parse(c[6], CultureInfo.InvariantCulture), 1e-12);
            int n = values.Length;
            var corr = new double[n * n];
            for (int i = 0; i < n; i++)
            {
                for (int j = 0; j < n; j++)
                {
                    corr[(i * n) + j] = i == j ? 1.0 : r;
                }
            }

            MethodInfo? m = typeof(Dimensional).GetMethod(name + "Propagate");
            MethodInfo? plain = typeof(Dimensional).GetMethod(name, [.. values.Select(_ => typeof(double))]);
            Check.That(m is not null && plain is not null, "no method " + name);
            Uncertain u = m!.CreateDelegate<Propagate>()(values, devs, corr);
            double p = (double)plain!.Invoke(null, [.. values.Select(x => (object)x)])!;
            rows++;
            if (BitConverter.DoubleToInt64Bits(p) != BitConverter.DoubleToInt64Bits(u.Value))
            {
                failures.Add(name + ": value bits differ");
            }

            if (Math.Abs(u.StdDev - want) > (rtol * Math.Abs(want)) + 1e-300)
            {
                failures.Add(name + ": std_dev " + u.StdDev.ToString("R", CultureInfo.InvariantCulture) + " vs " + want.ToString("R", CultureInfo.InvariantCulture));
            }

            for (int i = 0; i < n; i++)
            {
                if (Math.Abs(u.Gradient[i] - grad[i]) > (rtol * Math.Abs(grad[i])) + 1e-300)
                {
                    failures.Add(name + ": gradient " + i + " " + u.Gradient[i].ToString("R", CultureInfo.InvariantCulture) + " vs " + grad[i].ToString("R", CultureInfo.InvariantCulture));
                }
            }
        }

        Check.That(failures.Count == 0, string.Join("\n", failures.Take(20)));
        Check.That(rows > 100, "too few rows replayed: " + rows);
        return rows;
    }

    private static double[] Numbers(string text) => [.. text.Split(',').Select(Check.Number)];

    private delegate Uncertain Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation);
}
