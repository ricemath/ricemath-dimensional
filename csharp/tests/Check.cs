using System.Globalization;
using System.Reflection;

namespace RiceMath.Dimensional.Tests;

internal static class Check
{
    internal static void That(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    internal static string FindRoot()
    {
        string? dir = Directory.GetCurrentDirectory();
        while (dir is not null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_dimensional.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("the repository root was not found; pass it as the first argument");
    }

    internal static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    internal static MethodInfo? Method(string function, Type[] types) =>
        typeof(Dimensional).GetMethod(Pascal(function), BindingFlags.Public | BindingFlags.Static, types);

    internal static double Number(string text) => text.ToLowerInvariant() switch
    {
        "nan" => double.NaN,
        "inf" or "+inf" or "infinity" => double.PositiveInfinity,
        "-inf" or "-infinity" => double.NegativeInfinity,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    internal static Dimension[] Variables(string[] p, int n)
    {
        var v = new Dimension[n];
        for (int i = 0; i < n; i++)
        {
            v[i] = Dimension.FromArray(p.Skip(1 + (7 * i)).Take(7).Select(int.Parse).ToArray());
        }

        return v;
    }

    internal static string Join<T>(IEnumerable<T> values) =>
        string.Join(",", values.Select(x => Convert.ToString(x, CultureInfo.InvariantCulture)));
}
