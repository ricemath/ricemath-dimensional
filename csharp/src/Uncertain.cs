using System.Globalization;

namespace RiceMath.Dimensional;

/// <summary>A measured number: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation; 0 means an exact input. It must be finite and not negative.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact input: the standard deviation is 0.</summary>
    /// <param name="x">The exact value.</param>
    /// <returns>A measured number with no uncertainty.</returns>
    public static Measured Exact(double x) => new(x, 0);

    /// <summary>Throws when the standard deviation is negative, infinite or NaN.</summary>
    public void Check()
    {
        if (!(double.IsFinite(StdDev) && StdDev >= 0))
        {
            throw new DimensionalException(ErrorKind.BadStdDev, -1, "std_dev", "the standard deviation must be finite and not negative", 0, 0, 0, 0, 0, 0);
        }
    }

    /// <summary>Writes the value and the standard deviation as text.</summary>
    /// <returns>The text.</returns>
    public override string ToString() =>
        Value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + StdDev.ToString("R", CultureInfo.InvariantCulture);
}

/// <summary>The result of a call with measured inputs: the plain value, the standard deviation, the gradient and the warnings.</summary>
public sealed record Uncertain
{
    private readonly double stdDev;
    private readonly string reason;

    internal Uncertain(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string reason)
    {
        Value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        this.reason = reason;
    }

    /// <summary>Gets the nominal value. It has the same bits as the plain result.</summary>
    public double Value { get; }

    /// <summary>Gets the partial derivatives of the value for each input, in the order of the plain method.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>Gets the warnings, for example near_limit with the name of the input. It is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets a value that tells if the standard deviation can be read.</summary>
    public bool IsAvailable => reason.Length == 0;

    /// <summary>Gets the standard deviation. It throws <see cref="DimensionalException"/> with the reason when the output is unavailable.</summary>
    public double StdDev => IsAvailable
        ? stdDev
        : throw new DimensionalException(ErrorKind.Unavailable, -1, "std_dev", reason, 0, 0, 0, 0, 0, 0);

    /// <summary>Writes the value, the standard deviation and the warnings as text.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        string text = Value.ToString("R", CultureInfo.InvariantCulture) + " +/- " +
            (IsAvailable ? stdDev.ToString("R", CultureInfo.InvariantCulture) : "unavailable (" + reason + ")");
        return Warnings.Count == 0 ? text : text + " [" + string.Join("; ", Warnings) + "]";
    }

    internal static void CheckLengths(int n, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
    {
        if (values.Length != n || stdDevs.Length != n)
        {
            throw new ArgumentException("values and stdDevs must each hold " + n + " numbers");
        }

        if (!correlation.IsEmpty && correlation.Length != n * n)
        {
            throw new ArgumentException("correlation must be empty or hold " + (n * n) + " numbers");
        }
    }

    internal static Uncertain Make(double value, double stdDev, int note, ReadOnlySpan<double> gradient, string[] names)
    {
        var warnings = new List<string>();
        string reason = string.Empty;
        int kind = note % 256;
        int input = (note / 256) - 1;
        string name = input >= 0 && input < names.Length ? names[input] : "an input";
        if (kind == 1)
        {
            warnings.Add("near_limit: input " + name + " is within 2 standard deviations of its limit");
        }
        else if (kind == 2)
        {
            reason = "no linear uncertainty exists near input " + name;
        }

        return new Uncertain(value, stdDev, gradient.ToArray(), warnings, reason);
    }
}
