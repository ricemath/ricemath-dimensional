using RiceMath.Dimensional;

// Computes one Reynolds number, then shows how an error looks.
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
