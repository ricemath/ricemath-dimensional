namespace RiceMath.Dimensional;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input breaks a rule.</summary>
    InvalidInput = 1,

    /// <summary>The result has no value.</summary>
    NoValue = 2,

    /// <summary>A pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The C library stopped with an internal failure.</summary>
    Panic = 4,

    /// <summary>The C library gave a kind this package does not know.</summary>
    UnknownError = 5,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 6,

    /// <summary>A correlation matrix breaks a rule.</summary>
    BadCorrelation = 7,

    /// <summary>The output has no usable standard deviation.</summary>
    Unavailable = 8,
}

/// <summary>Thrown when the C library rejects a call. It holds the fields of the C error detail.</summary>
public sealed class DimensionalException : Exception
{
    internal DimensionalException(ErrorKind kind, int parameter, string field, string reason, uint set, ulong expected, ulong found, ulong index, double expectedValue, double foundValue)
        : base(kind + (field.Length == 0 ? string.Empty : " in " + field) + (reason.Length == 0 ? string.Empty : ": " + reason))
    {
        Kind = kind;
        Parameter = parameter;
        Field = field;
        Reason = reason;
        Expected = (set & 1) != 0 ? expected : null;
        Found = (set & 2) != 0 ? found : null;
        Index = (set & 4) != 0 ? index : null;
        ExpectedValue = (set & 8) != 0 ? expectedValue : null;
        FoundValue = (set & 16) != 0 ? foundValue : null;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the C parameter, or -1 when no parameter applies.</summary>
    public int Parameter { get; }

    /// <summary>Gets the name of the field that broke a rule, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in plain words, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected whole number, when the library gave one.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the whole number that was found, when the library gave one.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the position, when the library gave one.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected floating-point value, when the library gave one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the floating-point value that was found, when the library gave one.</summary>
    public double? FoundValue { get; }
}
