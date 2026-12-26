namespace RiceMath.Dimensional;

public static unsafe partial class Dimensional
{
    private static readonly string[] ReynoldsNames = ["rho", "v", "l", "mu"];

    /// <summary>Calculates the reynolds number with a measured number for each input.</summary>
    public static Uncertain Reynolds(Measured rho, Measured v, Measured l, Measured mu) =>
        ReynoldsPropagate([rho.Value, v.Value, l.Value, mu.Value], [rho.StdDev, v.StdDev, l.StdDev, mu.StdDev]);

    /// <summary>Calculates the reynolds number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain ReynoldsPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(4, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[4];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_reynolds_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 4), ReynoldsNames);
    }

    private static readonly string[] ReynoldsKinematicNames = ["v", "l", "nu"];

    /// <summary>Calculates the reynolds kinematic number with a measured number for each input.</summary>
    public static Uncertain ReynoldsKinematic(Measured v, Measured l, Measured nu) =>
        ReynoldsKinematicPropagate([v.Value, l.Value, nu.Value], [v.StdDev, l.StdDev, nu.StdDev]);

    /// <summary>Calculates the reynolds kinematic number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain ReynoldsKinematicPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_reynolds_kinematic_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), ReynoldsKinematicNames);
    }

    private static readonly string[] MachNames = ["v", "c"];

    /// <summary>Calculates the mach number with a measured number for each input.</summary>
    public static Uncertain Mach(Measured v, Measured c) =>
        MachPropagate([v.Value, c.Value], [v.StdDev, c.StdDev]);

    /// <summary>Calculates the mach number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain MachPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(2, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[2];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_mach_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 2), MachNames);
    }

    private static readonly string[] FroudeNames = ["v", "g", "l"];

    /// <summary>Calculates the froude number with a measured number for each input.</summary>
    public static Uncertain Froude(Measured v, Measured g, Measured l) =>
        FroudePropagate([v.Value, g.Value, l.Value], [v.StdDev, g.StdDev, l.StdDev]);

    /// <summary>Calculates the froude number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain FroudePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_froude_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), FroudeNames);
    }

    private static readonly string[] EulerNames = ["dp", "rho", "v"];

    /// <summary>Calculates the euler number with a measured number for each input.</summary>
    public static Uncertain Euler(Measured dp, Measured rho, Measured v) =>
        EulerPropagate([dp.Value, rho.Value, v.Value], [dp.StdDev, rho.StdDev, v.StdDev]);

    /// <summary>Calculates the euler number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain EulerPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_euler_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), EulerNames);
    }

    private static readonly string[] StrouhalNames = ["f", "l", "v"];

    /// <summary>Calculates the strouhal number with a measured number for each input.</summary>
    public static Uncertain Strouhal(Measured f, Measured l, Measured v) =>
        StrouhalPropagate([f.Value, l.Value, v.Value], [f.StdDev, l.StdDev, v.StdDev]);

    /// <summary>Calculates the strouhal number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain StrouhalPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_strouhal_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), StrouhalNames);
    }

    private static readonly string[] KnudsenNames = ["lambda", "l"];

    /// <summary>Calculates the knudsen number with a measured number for each input.</summary>
    public static Uncertain Knudsen(Measured lambda, Measured l) =>
        KnudsenPropagate([lambda.Value, l.Value], [lambda.StdDev, l.StdDev]);

    /// <summary>Calculates the knudsen number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain KnudsenPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(2, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[2];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_knudsen_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 2), KnudsenNames);
    }

    private static readonly string[] WeberNames = ["rho", "v", "l", "sigma"];

    /// <summary>Calculates the weber number with a measured number for each input.</summary>
    public static Uncertain Weber(Measured rho, Measured v, Measured l, Measured sigma) =>
        WeberPropagate([rho.Value, v.Value, l.Value, sigma.Value], [rho.StdDev, v.StdDev, l.StdDev, sigma.StdDev]);

    /// <summary>Calculates the weber number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain WeberPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(4, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[4];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_weber_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 4), WeberNames);
    }

    private static readonly string[] CapillaryNames = ["mu", "v", "sigma"];

    /// <summary>Calculates the capillary number with a measured number for each input.</summary>
    public static Uncertain Capillary(Measured mu, Measured v, Measured sigma) =>
        CapillaryPropagate([mu.Value, v.Value, sigma.Value], [mu.StdDev, v.StdDev, sigma.StdDev]);

    /// <summary>Calculates the capillary number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain CapillaryPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_capillary_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), CapillaryNames);
    }

    private static readonly string[] BondNames = ["drho", "g", "l", "sigma"];

    /// <summary>Calculates the bond number with a measured number for each input.</summary>
    public static Uncertain Bond(Measured drho, Measured g, Measured l, Measured sigma) =>
        BondPropagate([drho.Value, g.Value, l.Value, sigma.Value], [drho.StdDev, g.StdDev, l.StdDev, sigma.StdDev]);

    /// <summary>Calculates the bond number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain BondPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(4, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[4];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_bond_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 4), BondNames);
    }

    private static readonly string[] PrandtlNames = ["cp", "mu", "k"];

    /// <summary>Calculates the prandtl number with a measured number for each input.</summary>
    public static Uncertain Prandtl(Measured cp, Measured mu, Measured k) =>
        PrandtlPropagate([cp.Value, mu.Value, k.Value], [cp.StdDev, mu.StdDev, k.StdDev]);

    /// <summary>Calculates the prandtl number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain PrandtlPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_prandtl_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), PrandtlNames);
    }

    private static readonly string[] NusseltNames = ["h", "l", "k"];

    /// <summary>Calculates the nusselt number with a measured number for each input.</summary>
    public static Uncertain Nusselt(Measured h, Measured l, Measured k) =>
        NusseltPropagate([h.Value, l.Value, k.Value], [h.StdDev, l.StdDev, k.StdDev]);

    /// <summary>Calculates the nusselt number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain NusseltPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_nusselt_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), NusseltNames);
    }

    private static readonly string[] BiotNames = ["h", "l", "k"];

    /// <summary>Calculates the biot number with a measured number for each input.</summary>
    public static Uncertain Biot(Measured h, Measured l, Measured k) =>
        BiotPropagate([h.Value, l.Value, k.Value], [h.StdDev, l.StdDev, k.StdDev]);

    /// <summary>Calculates the biot number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain BiotPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_biot_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), BiotNames);
    }

    private static readonly string[] PecletNames = ["v", "l", "alpha"];

    /// <summary>Calculates the peclet number with a measured number for each input.</summary>
    public static Uncertain Peclet(Measured v, Measured l, Measured alpha) =>
        PecletPropagate([v.Value, l.Value, alpha.Value], [v.StdDev, l.StdDev, alpha.StdDev]);

    /// <summary>Calculates the peclet number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain PecletPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_peclet_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), PecletNames);
    }

    private static readonly string[] StantonNames = ["h", "rho", "v", "cp"];

    /// <summary>Calculates the stanton number with a measured number for each input.</summary>
    public static Uncertain Stanton(Measured h, Measured rho, Measured v, Measured cp) =>
        StantonPropagate([h.Value, rho.Value, v.Value, cp.Value], [h.StdDev, rho.StdDev, v.StdDev, cp.StdDev]);

    /// <summary>Calculates the stanton number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain StantonPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(4, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[4];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_stanton_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 4), StantonNames);
    }

    private static readonly string[] FourierNames = ["alpha", "t", "l"];

    /// <summary>Calculates the fourier number with a measured number for each input.</summary>
    public static Uncertain Fourier(Measured alpha, Measured t, Measured l) =>
        FourierPropagate([alpha.Value, t.Value, l.Value], [alpha.StdDev, t.StdDev, l.StdDev]);

    /// <summary>Calculates the fourier number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain FourierPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_fourier_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), FourierNames);
    }

    private static readonly string[] SchmidtNames = ["nu", "d"];

    /// <summary>Calculates the schmidt number with a measured number for each input.</summary>
    public static Uncertain Schmidt(Measured nu, Measured d) =>
        SchmidtPropagate([nu.Value, d.Value], [nu.StdDev, d.StdDev]);

    /// <summary>Calculates the schmidt number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain SchmidtPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(2, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[2];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_schmidt_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 2), SchmidtNames);
    }

    private static readonly string[] SherwoodNames = ["hm", "l", "d"];

    /// <summary>Calculates the sherwood number with a measured number for each input.</summary>
    public static Uncertain Sherwood(Measured hm, Measured l, Measured d) =>
        SherwoodPropagate([hm.Value, l.Value, d.Value], [hm.StdDev, l.StdDev, d.StdDev]);

    /// <summary>Calculates the sherwood number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain SherwoodPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_sherwood_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), SherwoodNames);
    }

    private static readonly string[] LewisNames = ["alpha", "d"];

    /// <summary>Calculates the lewis number with a measured number for each input.</summary>
    public static Uncertain Lewis(Measured alpha, Measured d) =>
        LewisPropagate([alpha.Value, d.Value], [alpha.StdDev, d.StdDev]);

    /// <summary>Calculates the lewis number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain LewisPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(2, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[2];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_lewis_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 2), LewisNames);
    }

    private static readonly string[] MassPecletNames = ["v", "l", "d"];

    /// <summary>Calculates the mass peclet number with a measured number for each input.</summary>
    public static Uncertain MassPeclet(Measured v, Measured l, Measured d) =>
        MassPecletPropagate([v.Value, l.Value, d.Value], [v.StdDev, l.StdDev, d.StdDev]);

    /// <summary>Calculates the mass peclet number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain MassPecletPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_mass_peclet_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), MassPecletNames);
    }

    private static readonly string[] GrashofNames = ["g", "beta", "dt", "l", "nu"];

    /// <summary>Calculates the grashof number with a measured number for each input.</summary>
    public static Uncertain Grashof(Measured g, Measured beta, Measured dt, Measured l, Measured nu) =>
        GrashofPropagate([g.Value, beta.Value, dt.Value, l.Value, nu.Value], [g.StdDev, beta.StdDev, dt.StdDev, l.StdDev, nu.StdDev]);

    /// <summary>Calculates the grashof number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain GrashofPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(5, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[5];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_grashof_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 5), GrashofNames);
    }

    private static readonly string[] RayleighNames = ["g", "beta", "dt", "l", "nu", "alpha"];

    /// <summary>Calculates the rayleigh number with a measured number for each input.</summary>
    public static Uncertain Rayleigh(Measured g, Measured beta, Measured dt, Measured l, Measured nu, Measured alpha) =>
        RayleighPropagate([g.Value, beta.Value, dt.Value, l.Value, nu.Value, alpha.Value], [g.StdDev, beta.StdDev, dt.StdDev, l.StdDev, nu.StdDev, alpha.StdDev]);

    /// <summary>Calculates the rayleigh number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain RayleighPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(6, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[6];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_rayleigh_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 6), RayleighNames);
    }

    private static readonly string[] RichardsonNames = ["g", "beta", "dt", "l", "v"];

    /// <summary>Calculates the richardson number with a measured number for each input.</summary>
    public static Uncertain Richardson(Measured g, Measured beta, Measured dt, Measured l, Measured v) =>
        RichardsonPropagate([g.Value, beta.Value, dt.Value, l.Value, v.Value], [g.StdDev, beta.StdDev, dt.StdDev, l.StdDev, v.StdDev]);

    /// <summary>Calculates the richardson number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain RichardsonPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(5, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[5];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_richardson_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 5), RichardsonNames);
    }

    private static readonly string[] EckertNames = ["v", "cp", "dt"];

    /// <summary>Calculates the eckert number with a measured number for each input.</summary>
    public static Uncertain Eckert(Measured v, Measured cp, Measured dt) =>
        EckertPropagate([v.Value, cp.Value, dt.Value], [v.StdDev, cp.StdDev, dt.StdDev]);

    /// <summary>Calculates the eckert number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain EckertPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_eckert_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), EckertNames);
    }

    private static readonly string[] ArchimedesNames = ["rho", "drho", "g", "l", "mu"];

    /// <summary>Calculates the archimedes number with a measured number for each input.</summary>
    public static Uncertain Archimedes(Measured rho, Measured drho, Measured g, Measured l, Measured mu) =>
        ArchimedesPropagate([rho.Value, drho.Value, g.Value, l.Value, mu.Value], [rho.StdDev, drho.StdDev, g.StdDev, l.StdDev, mu.StdDev]);

    /// <summary>Calculates the archimedes number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain ArchimedesPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(5, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[5];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_archimedes_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 5), ArchimedesNames);
    }

    private static readonly string[] GalileiNames = ["g", "l", "nu"];

    /// <summary>Calculates the galilei number with a measured number for each input.</summary>
    public static Uncertain Galilei(Measured g, Measured l, Measured nu) =>
        GalileiPropagate([g.Value, l.Value, nu.Value], [g.StdDev, l.StdDev, nu.StdDev]);

    /// <summary>Calculates the galilei number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain GalileiPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_galilei_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), GalileiNames);
    }

    private static readonly string[] MortonNames = ["g", "mu", "drho", "rho", "sigma"];

    /// <summary>Calculates the morton number with a measured number for each input.</summary>
    public static Uncertain Morton(Measured g, Measured mu, Measured drho, Measured rho, Measured sigma) =>
        MortonPropagate([g.Value, mu.Value, drho.Value, rho.Value, sigma.Value], [g.StdDev, mu.StdDev, drho.StdDev, rho.StdDev, sigma.StdDev]);

    /// <summary>Calculates the morton number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain MortonPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(5, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[5];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_morton_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 5), MortonNames);
    }

    private static readonly string[] OhnesorgeNames = ["mu", "rho", "sigma", "l"];

    /// <summary>Calculates the ohnesorge number with a measured number for each input.</summary>
    public static Uncertain Ohnesorge(Measured mu, Measured rho, Measured sigma, Measured l) =>
        OhnesorgePropagate([mu.Value, rho.Value, sigma.Value, l.Value], [mu.StdDev, rho.StdDev, sigma.StdDev, l.StdDev]);

    /// <summary>Calculates the ohnesorge number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain OhnesorgePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(4, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[4];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_ohnesorge_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 4), OhnesorgeNames);
    }

    private static readonly string[] DeanNames = ["rho", "v", "d", "mu", "dc"];

    /// <summary>Calculates the dean number with a measured number for each input.</summary>
    public static Uncertain Dean(Measured rho, Measured v, Measured d, Measured mu, Measured dc) =>
        DeanPropagate([rho.Value, v.Value, d.Value, mu.Value, dc.Value], [rho.StdDev, v.StdDev, d.StdDev, mu.StdDev, dc.StdDev]);

    /// <summary>Calculates the dean number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain DeanPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(5, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[5];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_dean_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 5), DeanNames);
    }

    private static readonly string[] RossbyNames = ["v", "f", "l"];

    /// <summary>Calculates the rossby number with a measured number for each input.</summary>
    public static Uncertain Rossby(Measured v, Measured f, Measured l) =>
        RossbyPropagate([v.Value, f.Value, l.Value], [v.StdDev, f.StdDev, l.StdDev]);

    /// <summary>Calculates the rossby number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain RossbyPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_rossby_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), RossbyNames);
    }

    private static readonly string[] EkmanNames = ["nu", "f", "l"];

    /// <summary>Calculates the ekman number with a measured number for each input.</summary>
    public static Uncertain Ekman(Measured nu, Measured f, Measured l) =>
        EkmanPropagate([nu.Value, f.Value, l.Value], [nu.StdDev, f.StdDev, l.StdDev]);

    /// <summary>Calculates the ekman number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain EkmanPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_ekman_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), EkmanNames);
    }

    private static readonly string[] CauchyNames = ["rho", "v", "kBulk"];

    /// <summary>Calculates the cauchy number with a measured number for each input.</summary>
    public static Uncertain Cauchy(Measured rho, Measured v, Measured kBulk) =>
        CauchyPropagate([rho.Value, v.Value, kBulk.Value], [rho.StdDev, v.StdDev, kBulk.StdDev]);

    /// <summary>Calculates the cauchy number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain CauchyPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_cauchy_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), CauchyNames);
    }

    private static readonly string[] StokesNumberNames = ["tau", "v", "l"];

    /// <summary>Calculates the stokes number number with a measured number for each input.</summary>
    public static Uncertain StokesNumber(Measured tau, Measured v, Measured l) =>
        StokesNumberPropagate([tau.Value, v.Value, l.Value], [tau.StdDev, v.StdDev, l.StdDev]);

    /// <summary>Calculates the stokes number number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain StokesNumberPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_stokes_number_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), StokesNumberNames);
    }

    private static readonly string[] HartmannNames = ["b", "l", "sigmaE", "mu"];

    /// <summary>Calculates the hartmann number with a measured number for each input.</summary>
    public static Uncertain Hartmann(Measured b, Measured l, Measured sigmaE, Measured mu) =>
        HartmannPropagate([b.Value, l.Value, sigmaE.Value, mu.Value], [b.StdDev, l.StdDev, sigmaE.StdDev, mu.StdDev]);

    /// <summary>Calculates the hartmann number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain HartmannPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(4, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[4];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_hartmann_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 4), HartmannNames);
    }

    private static readonly string[] JakobNames = ["cp", "dt", "hFg"];

    /// <summary>Calculates the jakob number with a measured number for each input.</summary>
    public static Uncertain Jakob(Measured cp, Measured dt, Measured hFg) =>
        JakobPropagate([cp.Value, dt.Value, hFg.Value], [cp.StdDev, dt.StdDev, hFg.StdDev]);

    /// <summary>Calculates the jakob number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain JakobPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_jakob_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), JakobNames);
    }

    private static readonly string[] StefanNames = ["cp", "dt", "lF"];

    /// <summary>Calculates the stefan number with a measured number for each input.</summary>
    public static Uncertain Stefan(Measured cp, Measured dt, Measured lF) =>
        StefanPropagate([cp.Value, dt.Value, lF.Value], [cp.StdDev, dt.StdDev, lF.StdDev]);

    /// <summary>Calculates the stefan number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain StefanPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_stefan_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), StefanNames);
    }

    private static readonly string[] GraetzNames = ["v", "d", "x", "alpha"];

    /// <summary>Calculates the graetz number with a measured number for each input.</summary>
    public static Uncertain Graetz(Measured v, Measured d, Measured x, Measured alpha) =>
        GraetzPropagate([v.Value, d.Value, x.Value, alpha.Value], [v.StdDev, d.StdDev, x.StdDev, alpha.StdDev]);

    /// <summary>Calculates the graetz number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain GraetzPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(4, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[4];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_graetz_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 4), GraetzNames);
    }

    private static readonly string[] BoilingNames = ["q", "massFlux", "hFg"];

    /// <summary>Calculates the boiling number with a measured number for each input.</summary>
    public static Uncertain Boiling(Measured q, Measured massFlux, Measured hFg) =>
        BoilingPropagate([q.Value, massFlux.Value, hFg.Value], [q.StdDev, massFlux.StdDev, hFg.StdDev]);

    /// <summary>Calculates the boiling number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain BoilingPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_boiling_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), BoilingNames);
    }

    private static readonly string[] DamkohlerNames = ["k", "l", "v"];

    /// <summary>Calculates the damkohler number with a measured number for each input.</summary>
    public static Uncertain Damkohler(Measured k, Measured l, Measured v) =>
        DamkohlerPropagate([k.Value, l.Value, v.Value], [k.StdDev, l.StdDev, v.StdDev]);

    /// <summary>Calculates the damkohler number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain DamkohlerPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_damkohler_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), DamkohlerNames);
    }

    private static readonly string[] ThieleModulusNames = ["l", "k", "d"];

    /// <summary>Calculates the thiele modulus number with a measured number for each input.</summary>
    public static Uncertain ThieleModulus(Measured l, Measured k, Measured d) =>
        ThieleModulusPropagate([l.Value, k.Value, d.Value], [l.StdDev, k.StdDev, d.StdDev]);

    /// <summary>Calculates the thiele modulus number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain ThieleModulusPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_thiele_modulus_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), ThieleModulusNames);
    }

    private static readonly string[] MassStantonNames = ["hm", "v"];

    /// <summary>Calculates the mass stanton number with a measured number for each input.</summary>
    public static Uncertain MassStanton(Measured hm, Measured v) =>
        MassStantonPropagate([hm.Value, v.Value], [hm.StdDev, v.StdDev]);

    /// <summary>Calculates the mass stanton number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain MassStantonPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(2, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[2];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_mass_stanton_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 2), MassStantonNames);
    }

    private static readonly string[] MassBiotNames = ["hm", "l", "d"];

    /// <summary>Calculates the mass biot number with a measured number for each input.</summary>
    public static Uncertain MassBiot(Measured hm, Measured l, Measured d) =>
        MassBiotPropagate([hm.Value, l.Value, d.Value], [hm.StdDev, l.StdDev, d.StdDev]);

    /// <summary>Calculates the mass biot number from spans of values and standard deviations, with an optional correlation matrix (row by row, empty for independent inputs).</summary>
    public static Uncertain MassBiotPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation = default)
    {
        Uncertain.CheckLengths(3, values, stdDevs, correlation);
        double value;
        double stdDev;
        int note;
        double* grad = stackalloc double[3];
        ErrorDetail det = default;
        fixed (double* pv = values, ps = stdDevs, pc = correlation)
        {
            Native.Check(Native.rm_dimensional_mass_biot_propagate(pv, ps, pc, &value, &stdDev, &note, grad, &det), &det);
        }

        return Uncertain.Make(value, stdDev, note, new ReadOnlySpan<double>(grad, 3), MassBiotNames);
    }
}
