namespace RiceMath.Dimensional.Tests;

// Given 4 threads that call the library at the same time, when each thread repeats the same
// calls, then every result equals the result of one thread.
internal static class ThreadTest
{
    internal static string Run(string root)
    {
        _ = root;
        double expected = Dimensional.Reynolds(1000.0, 2.0, 0.5, 0.001);
        Dimension[] vars = [new(1, -3, 0, 0, 0, 0, 0), new(0, 1, -1, 0, 0, 0, 0), new(0, 1, 0, 0, 0, 0, 0), new(1, -1, -1, 0, 0, 0, 0)];
        int rank = Dimensional.Rank(vars);
        var errors = new List<string>();
        Thread[] threads = [.. Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            for (int i = 0; i < 2000; i++)
            {
                try
                {
                    double got = Dimensional.Reynolds(1000.0, 2.0, 0.5, 0.001);
                    if (got != expected || Dimensional.Rank(vars) != rank)
                    {
                        throw new InvalidOperationException("a result differs");
                    }

                    try
                    {
                        _ = Dimensional.Reynolds(-1.0, 1.0, 1.0, 1.0);
                        throw new InvalidOperationException("no error");
                    }
                    catch (DimensionalException e) when (e.Field == "rho")
                    {
                        // This is the expected error.
                    }
                }
                catch (InvalidOperationException e)
                {
                    lock (errors)
                    {
                        errors.Add("thread " + t + ": " + e.Message);
                    }

                    return;
                }
            }
        }))];
        foreach (Thread t in threads)
        {
            t.Start();
        }

        foreach (Thread t in threads)
        {
            t.Join();
        }

        Check.That(errors.Count == 0, string.Join("; ", errors));
        return "4 threads agree";
    }
}
