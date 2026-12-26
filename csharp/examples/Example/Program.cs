using RiceMath.Dimensional;

// With the argument "uncertain" it shows the call with measured numbers; with no argument it
// computes one Reynolds number, then shows how an error looks.
if (args.Length > 0 && args[0] == "uncertain")
{
    Uncertain u = Dimensional.Reynolds(Measured.Exact(998.2), new Measured(1.5, 0.03), Measured.Exact(0.05), Measured.Exact(0.001002));
    Console.WriteLine("value: " + u.Value.ToString(System.Globalization.CultureInfo.InvariantCulture));
    Console.WriteLine("std_dev: " + u.StdDev.ToString(System.Globalization.CultureInfo.InvariantCulture));
    Console.WriteLine(Dimensional.Mach(new Measured(2.0, 0.1), new Measured(1.0, 0.6)));
    return;
}

double re = Dimensional.Reynolds(998.2, 1.5, 0.05, 0.001002);
Console.WriteLine("Reynolds number: " + re.ToString(System.Globalization.CultureInfo.InvariantCulture));
try
{
    Dimensional.Reynolds(-1.0, 1.5, 0.05, 0.001002);
}
catch (DimensionalException e)
{
    Console.WriteLine("kind: " + e.Kind);
    Console.WriteLine("field: " + e.Field);
    Console.WriteLine("reason: " + e.Reason);
}
