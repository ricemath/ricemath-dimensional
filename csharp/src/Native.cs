using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Dimensional;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDimension
{
    public fixed int Exponents[7];
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeRational
{
    public long Num;
    public long Den;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeEchelon
{
    public fixed long Entries[7 * 16 * 2];
    public fixed int Pivots[7];
    public int Rank;
    public int Variables;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeNumber
{
    public fixed byte Symbol[8];
    public fixed byte Name[32];
    public fixed byte Function[16];
    public fixed byte Definition[32];
    public int Denominator;
    public int FactorCount;
    public fixed byte Factors[6 * 40];
}

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_dimensional_capi";
    internal const string Variable = "RICEMATH_DIMENSIONAL_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_dimensional_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_dimensional_capi.dylib"
        : "libricemath_dimensional_capi.so";

    internal static string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }

    internal static void Check(int code, ErrorDetail* d)
    {
        if (code == 0)
        {
            return;
        }

        int kind = code & 0xFF;
        int parameter = (code >> 8) - 1;
        ErrorKind k = kind is >= 1 and <= 8 ? (ErrorKind)kind : ErrorKind.UnknownError;
        throw new DimensionalException(k, parameter, Text(d->Field, 32), Text(d->Reason, 128), d->Set, d->Expected, d->Found, d->Index, d->ExpectedValue, d->FoundValue);
    }

    internal static NativeDimension[] Pack(ReadOnlySpan<Dimension> v)
    {
        var r = new NativeDimension[Math.Max(1, v.Length)];
        fixed (NativeDimension* p = r)
        {
            for (int i = 0; i < v.Length; i++)
            {
                Set(&p[i], v[i]);
            }
        }

        return r;
    }

    internal static void Set(NativeDimension* p, Dimension d)
    {
        p->Exponents[0] = d.M;
        p->Exponents[1] = d.L;
        p->Exponents[2] = d.T;
        p->Exponents[3] = d.I;
        p->Exponents[4] = d.Theta;
        p->Exponents[5] = d.N;
        p->Exponents[6] = d.J;
    }

    internal static Dimension Get(int* e) => new(e[0], e[1], e[2], e[3], e[4], e[5], e[6]);

    internal static NativeRational[] Pack(ReadOnlySpan<Rational> v)
    {
        var r = new NativeRational[Math.Max(1, v.Length)];
        for (int i = 0; i < v.Length; i++)
        {
            r[i] = new NativeRational { Num = v[i].Num, Den = v[i].Den };
        }

        return r;
    }

    internal static nuint[] Sizes(ReadOnlySpan<int> v)
    {
        var r = new nuint[Math.Max(1, v.Length)];
        for (int i = 0; i < v.Length; i++)
        {
            if (v[i] < 0)
            {
                throw new ArgumentOutOfRangeException(nameof(v), "a position cannot be negative");
            }

            r[i] = (nuint)v[i];
        }

        return r;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out IntPtr own))
            {
                return own;
            }

            throw new DllNotFoundException($"The file named by {Variable} cannot be loaded: {file}. Set {Variable} to a built {FileName}.");
        }

        string rid = (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux")
            + "-" + RuntimeInformation.OSArchitecture.ToString().ToLowerInvariant();
        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr inPackage))
        {
            return inPackage;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException($"The C library {FileName} was not found. Set the environment variable {Variable} to the full path of {FileName}.");
    }

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_echelon_form(NativeDimension* vars, nuint varsLen, NativeEchelon* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rank(NativeDimension* vars, nuint varsLen, nuint* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_product_dimension(NativeDimension* vars, nuint varsLen, long* exponents, nuint exponentsLen, NativeDimension* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_nullspace_basis(NativeDimension* vars, nuint varsLen, long* result, nuint outLen, nuint* outCount, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_default_repeating(NativeDimension* vars, nuint varsLen, nuint* result, nuint outLen, nuint* outCount, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_pi_groups(NativeDimension* vars, nuint varsLen, nuint* repeating, nuint repeatingLen, NativeRational* result, nuint outLen, nuint* outCount, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_dimension_product(NativeDimension* a, NativeDimension* b, NativeDimension* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_dimension_quotient(NativeDimension* a, NativeDimension* b, NativeDimension* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_dimension_power(NativeDimension* a, int k, NativeDimension* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rational_new(long num, long den, NativeRational* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rational_checked_add(NativeRational* a, NativeRational* b, NativeRational* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rational_checked_sub(NativeRational* a, NativeRational* b, NativeRational* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rational_checked_mul(NativeRational* a, NativeRational* b, NativeRational* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rational_checked_div(NativeRational* a, NativeRational* b, NativeRational* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rational_checked_neg(NativeRational* a, NativeRational* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_format_dimension(NativeDimension* d, byte* buf, nuint bufLen, nuint* textLen, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_parse_dimension(byte* text, nuint textLen, NativeDimension* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_find(byte* symbol, nuint symbolLen, NativeNumber* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_catalog(nuint index, NativeNumber* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial nuint rm_dimensional_catalog_len();

    [LibraryImport(Library)]
    internal static partial IntPtr rm_dimensional_version();

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_repeating_by_preference(NativeDimension* vars, nuint varsLen, nuint* order, nuint orderLen, nuint* result, nuint outLen, nuint* outCount, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_is_repeating_set(NativeDimension* vars, nuint varsLen, nuint* repeating, nuint repeatingLen, nuint* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_pi_value(NativeRational* group, nuint groupLen, double* values, nuint valuesLen, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_pi_value_f32(NativeRational* group, nuint groupLen, float* values, nuint valuesLen, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_prototype_value(NativeRational* group, nuint groupLen, double* model, nuint modelLen, double* prototype, nuint prototypeLen, nuint unknown, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_prototype_value_f32(NativeRational* group, nuint groupLen, float* model, nuint modelLen, float* prototype, nuint prototypeLen, nuint unknown, float* result, ErrorDetail* detail);
}
