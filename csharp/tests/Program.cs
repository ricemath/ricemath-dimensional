using RiceMath.Dimensional.Tests;

// The test program of the C# binding. It returns a non-zero exit code when a test fails.
string root = args.Length > 0 ? args[0] : Check.FindRoot();
var failures = new List<string>();
(string Name, Func<string, string> Run)[] tests =
[
    ("CoverageTest", CoverageTest.Run),
    ("ReplayTest", ReplayTest.Run),
    ("ErrorTest", ErrorTest.Run),
    ("ThreadTest", ThreadTest.Run),
    ("UncertainTest", UncertainTest.Run),
];
foreach ((string name, Func<string, string> run) in tests)
{
    try
    {
        Console.WriteLine(name + ": " + run(root));
    }
    catch (Exception e)
    {
        failures.Add(name);
        Console.Error.WriteLine(name + " FAILED: " + e.Message);
    }
}

if (failures.Count > 0)
{
    Console.Error.WriteLine("failed: " + string.Join(", ", failures));
    return 1;
}

Console.WriteLine("all tests passed");
return 0;
