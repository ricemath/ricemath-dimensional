namespace RiceMath.Dimensional.Tests;

// Given input that the C library rejects, when a method is called, then a C# exception names the
// error kind and its fields, and the process does not stop.
internal static class ErrorTest
{
    internal static string Run(string root)
    {
        _ = root;
        DimensionalException e = Expect(() => Dimensional.Reynolds(-1.0, 1.0, 1.0, 1.0));
        Check.That(e.Kind == ErrorKind.InvalidInput, "kind is " + e.Kind);
        Check.That(e.Field == "rho", "field is " + e.Field);
        Check.That(e.Reason.Length > 0, "the reason is empty");
        Check.That(e.Parameter == 0, "parameter is " + e.Parameter);
        Check.That(e.Message.Contains("rho", StringComparison.Ordinal), "message is " + e.Message);

        DimensionalException f = Expect(() => Dimensional.Reynolds(1.0f, 1.0f, -1.0f, 1.0f));
        Check.That(f.Kind == ErrorKind.InvalidInput && f.Field == "l" && f.Parameter == 2, "float error: " + f.Message);

        DimensionalException z = Expect(() => Dimensional.RationalNew(1, 0));
        Check.That(z.Kind == ErrorKind.InvalidInput, "zero denominator kind is " + z.Kind);

        DimensionalException p = Expect(() => Dimensional.ParseDimension("not a dimension ^^"));
        Check.That(p.Kind == ErrorKind.InvalidInput, "parse kind is " + p.Kind);

        DimensionalException n = Expect(() => Dimensional.Find("no such symbol"));
        Check.That(n.Kind is ErrorKind.NoValue or ErrorKind.InvalidInput, "find kind is " + n.Kind);

        DimensionalException c = Expect(() => Dimensional.Catalog(Dimensional.CatalogLen()));
        Check.That(c.Kind != ErrorKind.Panic, "catalog kind is " + c.Kind);

        DimensionalException r = Expect(() => Dimensional.Rank(ReadOnlySpan<Dimension>.Empty.ToArray()));
        Check.That(r.Kind == ErrorKind.InvalidInput, "empty rank kind is " + r.Kind);

        // The process keeps running and a good call still works after the errors.
        Check.That(Dimensional.Reynolds(1.0, 1.0, 1.0, 1.0) == 1.0, "a good call fails after an error");
        return "errors name the kind and the fields";
    }

    private static DimensionalException Expect(Action call)
    {
        try
        {
            call();
        }
        catch (DimensionalException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception was thrown");
    }

    private static DimensionalException Expect(Func<object> call) => Expect((Action)(() => _ = call()));
}
