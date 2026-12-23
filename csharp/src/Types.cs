using System.Globalization;

namespace RiceMath.Dimensional;

/// <summary>The exponents of the seven base quantities: mass, length, time, current, temperature, amount, light.</summary>
/// <param name="M">The power of mass.</param>
/// <param name="L">The power of length.</param>
/// <param name="T">The power of time.</param>
/// <param name="I">The power of electric current.</param>
/// <param name="Theta">The power of temperature.</param>
/// <param name="N">The power of amount of substance.</param>
/// <param name="J">The power of light intensity.</param>
public readonly record struct Dimension(int M, int L, int T, int I, int Theta, int N, int J)
{
    /// <summary>Gives the seven exponents in the order M, L, T, I, Theta, N, J.</summary>
    /// <returns>A new array of seven numbers.</returns>
    public int[] ToArray() => [M, L, T, I, Theta, N, J];

    /// <summary>Builds a dimension from seven exponents in the order M, L, T, I, Theta, N, J.</summary>
    /// <param name="e">Exactly seven exponents.</param>
    /// <returns>The dimension.</returns>
    public static Dimension FromArray(ReadOnlySpan<int> e)
    {
        if (e.Length != 7)
        {
            throw new ArgumentException("a dimension has 7 exponents, not " + e.Length, nameof(e));
        }

        return new Dimension(e[0], e[1], e[2], e[3], e[4], e[5], e[6]);
    }
}

/// <summary>A fraction of two 64-bit whole numbers.</summary>
/// <param name="Num">The numerator.</param>
/// <param name="Den">The denominator.</param>
public readonly record struct Rational(long Num, long Den)
{
    /// <inheritdoc />
    public override string ToString() =>
        Den == 1
            ? Num.ToString(CultureInfo.InvariantCulture)
            : Num.ToString(CultureInfo.InvariantCulture) + "/" + Den.ToString(CultureInfo.InvariantCulture);
}

/// <summary>The echelon form of a dimension matrix.</summary>
/// <param name="Entries">Seven rows, each with one fraction for every variable.</param>
/// <param name="Pivots">The pivot columns, one for each independent row.</param>
/// <param name="Rank">The rank of the matrix.</param>
/// <param name="Variables">The number of variables.</param>
public readonly record struct Echelon(Rational[][] Entries, int[] Pivots, int Rank, int Variables);

/// <summary>One factor of a named number.</summary>
/// <param name="Name">The name of the variable.</param>
/// <param name="Exponent">The power of the variable.</param>
/// <param name="Dimension">The dimension of the variable.</param>
public readonly record struct Factor(string Name, int Exponent, Dimension Dimension);

/// <summary>A named dimensionless number of the catalog, such as Reynolds.</summary>
/// <param name="Symbol">The short symbol, for example Re.</param>
/// <param name="Name">The full name.</param>
/// <param name="Function">The name of the function that calculates it.</param>
/// <param name="Definition">The definition as text.</param>
/// <param name="Denominator">The denominator of the powers.</param>
/// <param name="Factors">The variables of the definition.</param>
public readonly record struct NamedNumber(string Symbol, string Name, string Function, string Definition, int Denominator, Factor[] Factors);
