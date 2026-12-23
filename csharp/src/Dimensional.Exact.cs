using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Dimensional;

/// <summary>Methods for dimension matrices, fractions, named numbers and the exact calculations.</summary>
public static unsafe partial class Dimensional
{
    private const int MaxVariables = 16;

    /// <summary>Reduces the variables to echelon form.</summary>
    /// <param name="vars">The dimension of each variable, 1 to 16 of them.</param>
    /// <returns>The echelon form.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static Echelon EchelonForm(ReadOnlySpan<Dimension> vars)
    {
        NativeDimension[] v = Native.Pack(vars);
        NativeEchelon e = default;
        ErrorDetail d = default;
        int code;
        fixed (NativeDimension* p = v)
        {
            code = Native.rm_dimensional_echelon_form(p, (nuint)vars.Length, &e, &d);
        }

        Native.Check(code, &d);
        var entries = new Rational[7][];
        for (int r = 0; r < 7; r++)
        {
            entries[r] = new Rational[e.Variables];
            for (int c = 0; c < e.Variables; c++)
            {
                int at = ((r * MaxVariables) + c) * 2;
                entries[r][c] = new Rational(e.Entries[at], e.Entries[at + 1]);
            }
        }

        var pivots = new int[e.Rank];
        for (int i = 0; i < pivots.Length; i++)
        {
            pivots[i] = e.Pivots[i];
        }

        return new Echelon(entries, pivots, e.Rank, e.Variables);
    }

    /// <summary>Counts the independent measurement kinds in a list.</summary>
    /// <param name="vars">The dimension of each variable, 1 to 16 of them.</param>
    /// <returns>The rank.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static int Rank(ReadOnlySpan<Dimension> vars)
    {
        NativeDimension[] v = Native.Pack(vars);
        nuint result;
        ErrorDetail d = default;
        int code;
        fixed (NativeDimension* p = v)
        {
            code = Native.rm_dimensional_rank(p, (nuint)vars.Length, &result, &d);
        }

        Native.Check(code, &d);
        return (int)result;
    }

    /// <summary>Finds the dimension of a product of powered variables.</summary>
    /// <param name="vars">The dimension of each variable.</param>
    /// <param name="exponents">One whole power for each variable.</param>
    /// <returns>The dimension of the product.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static Dimension ProductDimension(ReadOnlySpan<Dimension> vars, ReadOnlySpan<long> exponents)
    {
        NativeDimension[] v = Native.Pack(vars);
        long[] x = new long[Math.Max(1, exponents.Length)];
        exponents.CopyTo(x);
        NativeDimension result = default;
        ErrorDetail d = default;
        int code;
        fixed (NativeDimension* p = v)
        fixed (long* q = x)
        {
            code = Native.rm_dimensional_product_dimension(p, (nuint)vars.Length, q, (nuint)exponents.Length, &result, &d);
        }

        Native.Check(code, &d);
        return Native.Get(result.Exponents);
    }

    /// <summary>Finds a basis of the null space: the whole-number powers whose product has no units.</summary>
    /// <param name="vars">The dimension of each variable.</param>
    /// <returns>One row of powers for each basis vector.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static long[][] NullspaceBasis(ReadOnlySpan<Dimension> vars)
    {
        NativeDimension[] v = Native.Pack(vars);
        long[] buffer = new long[MaxVariables * MaxVariables];
        nuint count;
        ErrorDetail d = default;
        int code;
        fixed (NativeDimension* p = v)
        fixed (long* q = buffer)
        {
            code = Native.rm_dimensional_nullspace_basis(p, (nuint)vars.Length, q, MaxVariables, &count, &d);
        }

        Native.Check(code, &d);
        var rows = new long[(int)count][];
        for (int i = 0; i < rows.Length; i++)
        {
            rows[i] = buffer.AsSpan(i * MaxVariables, vars.Length).ToArray();
        }

        return rows;
    }

    /// <summary>Chooses a default set of repeating variables.</summary>
    /// <param name="vars">The dimension of each variable.</param>
    /// <returns>The positions of the chosen variables.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static int[] DefaultRepeating(ReadOnlySpan<Dimension> vars)
    {
        NativeDimension[] v = Native.Pack(vars);
        nuint[] buffer = new nuint[MaxVariables];
        nuint count;
        ErrorDetail d = default;
        int code;
        fixed (NativeDimension* p = v)
        fixed (nuint* q = buffer)
        {
            code = Native.rm_dimensional_default_repeating(p, (nuint)vars.Length, q, MaxVariables, &count, &d);
        }

        Native.Check(code, &d);
        return ToInts(buffer, (int)count);
    }

    /// <summary>Builds the dimensionless groups for a chosen set of repeating variables.</summary>
    /// <param name="vars">The dimension of each variable.</param>
    /// <param name="repeating">The positions of the repeating variables.</param>
    /// <returns>One row of fractions for each group.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static Rational[][] PiGroups(ReadOnlySpan<Dimension> vars, ReadOnlySpan<int> repeating)
    {
        NativeDimension[] v = Native.Pack(vars);
        nuint[] r = Native.Sizes(repeating);
        var buffer = new NativeRational[MaxVariables * MaxVariables];
        nuint count;
        ErrorDetail d = default;
        int code;
        fixed (NativeDimension* p = v)
        fixed (nuint* q = r)
        fixed (NativeRational* o = buffer)
        {
            code = Native.rm_dimensional_pi_groups(p, (nuint)vars.Length, q, (nuint)repeating.Length, o, MaxVariables, &count, &d);
        }

        Native.Check(code, &d);
        var rows = new Rational[(int)count][];
        for (int i = 0; i < rows.Length; i++)
        {
            rows[i] = new Rational[vars.Length];
            for (int j = 0; j < vars.Length; j++)
            {
                NativeRational n = buffer[(i * MaxVariables) + j];
                rows[i][j] = new Rational(n.Num, n.Den);
            }
        }

        return rows;
    }

    /// <summary>Chooses repeating variables in your order of preference.</summary>
    /// <param name="vars">The dimension of each variable.</param>
    /// <param name="order">The positions of the variables, most preferred first.</param>
    /// <returns>The positions of the chosen variables.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static int[] RepeatingByPreference(ReadOnlySpan<Dimension> vars, ReadOnlySpan<int> order)
    {
        NativeDimension[] v = Native.Pack(vars);
        nuint[] o = Native.Sizes(order);
        nuint[] buffer = new nuint[MaxVariables];
        nuint count;
        ErrorDetail d = default;
        int code;
        fixed (NativeDimension* p = v)
        fixed (nuint* q = o)
        fixed (nuint* b = buffer)
        {
            code = Native.rm_dimensional_repeating_by_preference(p, (nuint)vars.Length, q, (nuint)order.Length, b, MaxVariables, &count, &d);
        }

        Native.Check(code, &d);
        return ToInts(buffer, (int)count);
    }

    /// <summary>Checks whether a chosen set of variables can cancel all the other units.</summary>
    /// <param name="vars">The dimension of each variable.</param>
    /// <param name="repeating">The positions of the chosen variables.</param>
    /// <returns>True when the set is a repeating set.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static bool IsRepeatingSet(ReadOnlySpan<Dimension> vars, ReadOnlySpan<int> repeating)
    {
        NativeDimension[] v = Native.Pack(vars);
        nuint[] r = Native.Sizes(repeating);
        nuint result;
        ErrorDetail d = default;
        int code;
        fixed (NativeDimension* p = v)
        fixed (nuint* q = r)
        {
            code = Native.rm_dimensional_is_repeating_set(p, (nuint)vars.Length, q, (nuint)repeating.Length, &result, &d);
        }

        Native.Check(code, &d);
        return result != 0;
    }

    /// <summary>Multiplies two dimensions.</summary>
    /// <param name="a">The first dimension.</param>
    /// <param name="b">The second dimension.</param>
    /// <returns>The product.</returns>
    /// <exception cref="DimensionalException">An exponent does not fit.</exception>
    public static Dimension DimensionProduct(Dimension a, Dimension b) => Combine(&Native.rm_dimensional_dimension_product, a, b);

    /// <summary>Divides one dimension by another.</summary>
    /// <param name="a">The numerator dimension.</param>
    /// <param name="b">The denominator dimension.</param>
    /// <returns>The quotient.</returns>
    /// <exception cref="DimensionalException">An exponent does not fit.</exception>
    public static Dimension DimensionQuotient(Dimension a, Dimension b) => Combine(&Native.rm_dimensional_dimension_quotient, a, b);

    /// <summary>Raises a dimension to a whole power.</summary>
    /// <param name="a">The dimension.</param>
    /// <param name="k">The power.</param>
    /// <returns>The dimension to the power k.</returns>
    /// <exception cref="DimensionalException">An exponent does not fit.</exception>
    public static Dimension DimensionPower(Dimension a, int k)
    {
        NativeDimension na = default;
        Native.Set(&na, a);
        NativeDimension result = default;
        ErrorDetail d = default;
        int code = Native.rm_dimensional_dimension_power(&na, k, &result, &d);
        Native.Check(code, &d);
        return Native.Get(result.Exponents);
    }

    /// <summary>Makes a fraction in lowest terms.</summary>
    /// <param name="num">The numerator.</param>
    /// <param name="den">The denominator; it cannot be 0.</param>
    /// <returns>The fraction.</returns>
    /// <exception cref="DimensionalException">The denominator is 0.</exception>
    public static Rational RationalNew(long num, long den)
    {
        NativeRational result = default;
        ErrorDetail d = default;
        int code = Native.rm_dimensional_rational_new(num, den, &result, &d);
        Native.Check(code, &d);
        return new Rational(result.Num, result.Den);
    }

    /// <summary>Adds two fractions.</summary>
    /// <param name="a">The first fraction.</param>
    /// <param name="b">The second fraction.</param>
    /// <returns>The sum.</returns>
    /// <exception cref="DimensionalException">The result does not fit.</exception>
    public static Rational RationalCheckedAdd(Rational a, Rational b) => Combine(&Native.rm_dimensional_rational_checked_add, a, b);

    /// <summary>Subtracts one fraction from another.</summary>
    /// <param name="a">The first fraction.</param>
    /// <param name="b">The fraction to subtract.</param>
    /// <returns>The difference.</returns>
    /// <exception cref="DimensionalException">The result does not fit.</exception>
    public static Rational RationalCheckedSub(Rational a, Rational b) => Combine(&Native.rm_dimensional_rational_checked_sub, a, b);

    /// <summary>Multiplies two fractions.</summary>
    /// <param name="a">The first fraction.</param>
    /// <param name="b">The second fraction.</param>
    /// <returns>The product.</returns>
    /// <exception cref="DimensionalException">The result does not fit.</exception>
    public static Rational RationalCheckedMul(Rational a, Rational b) => Combine(&Native.rm_dimensional_rational_checked_mul, a, b);

    /// <summary>Divides one fraction by another.</summary>
    /// <param name="a">The numerator fraction.</param>
    /// <param name="b">The divisor fraction; it cannot be 0.</param>
    /// <returns>The quotient.</returns>
    /// <exception cref="DimensionalException">The divisor is 0 or the result does not fit.</exception>
    public static Rational RationalCheckedDiv(Rational a, Rational b) => Combine(&Native.rm_dimensional_rational_checked_div, a, b);

    /// <summary>Changes the sign of a fraction.</summary>
    /// <param name="a">The fraction.</param>
    /// <returns>The negative of the fraction.</returns>
    /// <exception cref="DimensionalException">The result does not fit.</exception>
    public static Rational RationalCheckedNeg(Rational a)
    {
        NativeRational na = new() { Num = a.Num, Den = a.Den };
        NativeRational result = default;
        ErrorDetail d = default;
        int code = Native.rm_dimensional_rational_checked_neg(&na, &result, &d);
        Native.Check(code, &d);
        return new Rational(result.Num, result.Den);
    }

    /// <summary>Writes a dimension as text, for example M L T^-2.</summary>
    /// <param name="d">The dimension.</param>
    /// <returns>The text.</returns>
    /// <exception cref="DimensionalException">An exponent breaks a rule.</exception>
    public static string FormatDimension(Dimension d)
    {
        NativeDimension nd = default;
        Native.Set(&nd, d);
        byte* buffer = stackalloc byte[128];
        nuint length;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_format_dimension(&nd, buffer, 128, &length, &detail);
        Native.Check(code, &detail);
        return Native.Text(buffer, 128);
    }

    /// <summary>Reads a dimension from text.</summary>
    /// <param name="text">The text, for example M L T^-2.</param>
    /// <returns>The dimension.</returns>
    /// <exception cref="DimensionalException">The text cannot be read.</exception>
    public static Dimension ParseDimension(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        byte[] bytes = Utf8(text);
        NativeDimension result = default;
        ErrorDetail d = default;
        int code;
        fixed (byte* p = bytes)
        {
            code = Native.rm_dimensional_parse_dimension(p, (nuint)Encoding.UTF8.GetByteCount(text), &result, &d);
        }

        Native.Check(code, &d);
        return Native.Get(result.Exponents);
    }

    /// <summary>Finds a named number by its symbol.</summary>
    /// <param name="symbol">The symbol, for example Re.</param>
    /// <returns>The named number.</returns>
    /// <exception cref="DimensionalException">No number has that symbol.</exception>
    public static NamedNumber Find(string symbol)
    {
        ArgumentNullException.ThrowIfNull(symbol);
        byte[] bytes = Utf8(symbol);
        NativeNumber result = default;
        ErrorDetail d = default;
        int code;
        fixed (byte* p = bytes)
        {
            code = Native.rm_dimensional_find(p, (nuint)Encoding.UTF8.GetByteCount(symbol), &result, &d);
        }

        Native.Check(code, &d);
        return Convert(&result);
    }

    /// <summary>Gets one named number of the catalog.</summary>
    /// <param name="index">The position, from 0 up to but not including <see cref="CatalogLen"/>.</param>
    /// <returns>The named number.</returns>
    /// <exception cref="DimensionalException">The position is too large.</exception>
    public static NamedNumber Catalog(int index)
    {
        if (index < 0)
        {
            throw new ArgumentOutOfRangeException(nameof(index), "a position cannot be negative");
        }

        NativeNumber result = default;
        ErrorDetail d = default;
        int code = Native.rm_dimensional_catalog((nuint)index, &result, &d);
        Native.Check(code, &d);
        return Convert(&result);
    }

    /// <summary>Counts the named numbers of the catalog.</summary>
    /// <returns>The count.</returns>
    public static int CatalogLen() => (int)Native.rm_dimensional_catalog_len();

    /// <summary>Gives the version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_dimensional_version()) ?? string.Empty;

    /// <summary>Calculates the value of a dimensionless group.</summary>
    /// <param name="group">One power for each value.</param>
    /// <param name="values">The measured values.</param>
    /// <returns>The value of the group.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static double PiValue(ReadOnlySpan<Rational> group, ReadOnlySpan<double> values)
    {
        NativeRational[] g = Native.Pack(group);
        double[] x = Copy(values);
        double result;
        ErrorDetail d = default;
        int code;
        fixed (NativeRational* p = g)
        fixed (double* q = x)
        {
            code = Native.rm_dimensional_pi_value(p, (nuint)group.Length, q, (nuint)values.Length, &result, &d);
        }

        Native.Check(code, &d);
        return result;
    }

    /// <summary>Calculates the value of a dimensionless group in single precision.</summary>
    /// <param name="group">One power for each value.</param>
    /// <param name="values">The measured values.</param>
    /// <returns>The value of the group.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static float PiValue(ReadOnlySpan<Rational> group, ReadOnlySpan<float> values)
    {
        NativeRational[] g = Native.Pack(group);
        float[] x = Copy(values);
        float result;
        ErrorDetail d = default;
        int code;
        fixed (NativeRational* p = g)
        fixed (float* q = x)
        {
            code = Native.rm_dimensional_pi_value_f32(p, (nuint)group.Length, q, (nuint)values.Length, &result, &d);
        }

        Native.Check(code, &d);
        return result;
    }

    /// <summary>Finds the unknown value of a full-size system that keeps a group equal to the model.</summary>
    /// <param name="group">One power for each value.</param>
    /// <param name="model">The values of the model.</param>
    /// <param name="prototype">The values of the prototype; the unknown one is ignored.</param>
    /// <param name="unknown">The position of the unknown value.</param>
    /// <returns>The value of the unknown.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static double PrototypeValue(ReadOnlySpan<Rational> group, ReadOnlySpan<double> model, ReadOnlySpan<double> prototype, int unknown)
    {
        NativeRational[] g = Native.Pack(group);
        double[] m = Copy(model);
        double[] t = Copy(prototype);
        double result;
        ErrorDetail d = default;
        int code;
        fixed (NativeRational* p = g)
        fixed (double* a = m)
        fixed (double* b = t)
        {
            code = Native.rm_dimensional_prototype_value(p, (nuint)group.Length, a, (nuint)model.Length, b, (nuint)prototype.Length, Position(unknown), &result, &d);
        }

        Native.Check(code, &d);
        return result;
    }

    /// <summary>Finds the unknown value of a full-size system in single precision.</summary>
    /// <param name="group">One power for each value.</param>
    /// <param name="model">The values of the model.</param>
    /// <param name="prototype">The values of the prototype; the unknown one is ignored.</param>
    /// <param name="unknown">The position of the unknown value.</param>
    /// <returns>The value of the unknown.</returns>
    /// <exception cref="DimensionalException">An input breaks a rule.</exception>
    public static float PrototypeValue(ReadOnlySpan<Rational> group, ReadOnlySpan<float> model, ReadOnlySpan<float> prototype, int unknown)
    {
        NativeRational[] g = Native.Pack(group);
        float[] m = Copy(model);
        float[] t = Copy(prototype);
        float result;
        ErrorDetail d = default;
        int code;
        fixed (NativeRational* p = g)
        fixed (float* a = m)
        fixed (float* b = t)
        {
            code = Native.rm_dimensional_prototype_value_f32(p, (nuint)group.Length, a, (nuint)model.Length, b, (nuint)prototype.Length, Position(unknown), &result, &d);
        }

        Native.Check(code, &d);
        return result;
    }

    private static nuint Position(int unknown)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(unknown);
        return (nuint)unknown;
    }

    private static T[] Copy<T>(ReadOnlySpan<T> values)
    {
        var r = new T[Math.Max(1, values.Length)];
        values.CopyTo(r);
        return r;
    }

    private static byte[] Utf8(string text)
    {
        byte[] bytes = new byte[Math.Max(1, Encoding.UTF8.GetByteCount(text))];
        Encoding.UTF8.GetBytes(text, bytes);
        return bytes;
    }

    private static int[] ToInts(nuint[] buffer, int count)
    {
        var r = new int[count];
        for (int i = 0; i < count; i++)
        {
            r[i] = (int)buffer[i];
        }

        return r;
    }

    private static Dimension Combine(delegate*<NativeDimension*, NativeDimension*, NativeDimension*, ErrorDetail*, int> f, Dimension a, Dimension b)
    {
        NativeDimension na = default;
        NativeDimension nb = default;
        Native.Set(&na, a);
        Native.Set(&nb, b);
        NativeDimension result = default;
        ErrorDetail d = default;
        int code = f(&na, &nb, &result, &d);
        Native.Check(code, &d);
        return Native.Get(result.Exponents);
    }

    private static Rational Combine(delegate*<NativeRational*, NativeRational*, NativeRational*, ErrorDetail*, int> f, Rational a, Rational b)
    {
        NativeRational na = new() { Num = a.Num, Den = a.Den };
        NativeRational nb = new() { Num = b.Num, Den = b.Den };
        NativeRational result = default;
        ErrorDetail d = default;
        int code = f(&na, &nb, &result, &d);
        Native.Check(code, &d);
        return new Rational(result.Num, result.Den);
    }

    private static NamedNumber Convert(NativeNumber* n)
    {
        int count = Math.Min(n->FactorCount, 6);
        var factors = new Factor[count];
        for (int i = 0; i < count; i++)
        {
            byte* f = n->Factors + (i * 40);
            factors[i] = new Factor(Native.Text(f + 32, 8), *(int*)(f + 28), Native.Get((int*)f));
        }

        return new NamedNumber(
            Native.Text(n->Symbol, 8),
            Native.Text(n->Name, 32),
            Native.Text(n->Function, 16),
            Native.Text(n->Definition, 32),
            n->Denominator,
            factors);
    }
}
