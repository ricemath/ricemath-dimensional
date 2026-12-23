namespace RiceMath.Dimensional;

/// <summary>The dimensionless numbers of engineering, in double and single precision.</summary>
public static unsafe partial class Dimensional
{
    /// <summary>Calculates the reynolds number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The reynolds value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Reynolds(double rho, double v, double l, double mu)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_reynolds(rho, v, l, mu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the reynolds number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The reynolds value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Reynolds(float rho, float v, float l, float mu)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_reynolds_f32(rho, v, l, mu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the reynolds kinematic number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The reynolds kinematic value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double ReynoldsKinematic(double v, double l, double nu)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_reynolds_kinematic(v, l, nu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the reynolds kinematic number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The reynolds kinematic value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float ReynoldsKinematic(float v, float l, float nu)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_reynolds_kinematic_f32(v, l, nu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the mach number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="c">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The mach value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Mach(double v, double c)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_mach(v, c, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the mach number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="c">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The mach value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Mach(float v, float c)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_mach_f32(v, c, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the froude number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The froude value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Froude(double v, double g, double l)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_froude(v, g, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the froude number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The froude value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Froude(float v, float g, float l)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_froude_f32(v, g, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the euler number.</summary>
    /// <param name="dp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The euler value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Euler(double dp, double rho, double v)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_euler(dp, rho, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the euler number.</summary>
    /// <param name="dp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The euler value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Euler(float dp, float rho, float v)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_euler_f32(dp, rho, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the strouhal number.</summary>
    /// <param name="f">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The strouhal value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Strouhal(double f, double l, double v)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_strouhal(f, l, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the strouhal number.</summary>
    /// <param name="f">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The strouhal value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Strouhal(float f, float l, float v)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_strouhal_f32(f, l, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the knudsen number.</summary>
    /// <param name="lambda">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The knudsen value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Knudsen(double lambda, double l)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_knudsen(lambda, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the knudsen number.</summary>
    /// <param name="lambda">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The knudsen value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Knudsen(float lambda, float l)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_knudsen_f32(lambda, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the weber number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The weber value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Weber(double rho, double v, double l, double sigma)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_weber(rho, v, l, sigma, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the weber number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The weber value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Weber(float rho, float v, float l, float sigma)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_weber_f32(rho, v, l, sigma, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the capillary number.</summary>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The capillary value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Capillary(double mu, double v, double sigma)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_capillary(mu, v, sigma, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the capillary number.</summary>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The capillary value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Capillary(float mu, float v, float sigma)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_capillary_f32(mu, v, sigma, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the bond number.</summary>
    /// <param name="drho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The bond value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Bond(double drho, double g, double l, double sigma)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_bond(drho, g, l, sigma, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the bond number.</summary>
    /// <param name="drho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The bond value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Bond(float drho, float g, float l, float sigma)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_bond_f32(drho, g, l, sigma, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the prandtl number.</summary>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The prandtl value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Prandtl(double cp, double mu, double k)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_prandtl(cp, mu, k, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the prandtl number.</summary>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The prandtl value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Prandtl(float cp, float mu, float k)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_prandtl_f32(cp, mu, k, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the nusselt number.</summary>
    /// <param name="h">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The nusselt value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Nusselt(double h, double l, double k)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_nusselt(h, l, k, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the nusselt number.</summary>
    /// <param name="h">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The nusselt value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Nusselt(float h, float l, float k)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_nusselt_f32(h, l, k, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the biot number.</summary>
    /// <param name="h">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The biot value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Biot(double h, double l, double k)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_biot(h, l, k, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the biot number.</summary>
    /// <param name="h">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The biot value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Biot(float h, float l, float k)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_biot_f32(h, l, k, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the peclet number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The peclet value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Peclet(double v, double l, double alpha)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_peclet(v, l, alpha, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the peclet number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The peclet value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Peclet(float v, float l, float alpha)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_peclet_f32(v, l, alpha, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the stanton number.</summary>
    /// <param name="h">An input of the number; see the page for its unit and rule.</param>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The stanton value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Stanton(double h, double rho, double v, double cp)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_stanton(h, rho, v, cp, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the stanton number.</summary>
    /// <param name="h">An input of the number; see the page for its unit and rule.</param>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The stanton value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Stanton(float h, float rho, float v, float cp)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_stanton_f32(h, rho, v, cp, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the fourier number.</summary>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <param name="t">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The fourier value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Fourier(double alpha, double t, double l)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_fourier(alpha, t, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the fourier number.</summary>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <param name="t">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The fourier value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Fourier(float alpha, float t, float l)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_fourier_f32(alpha, t, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the schmidt number.</summary>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The schmidt value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Schmidt(double nu, double d)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_schmidt(nu, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the schmidt number.</summary>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The schmidt value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Schmidt(float nu, float d)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_schmidt_f32(nu, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the sherwood number.</summary>
    /// <param name="hm">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The sherwood value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Sherwood(double hm, double l, double d)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_sherwood(hm, l, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the sherwood number.</summary>
    /// <param name="hm">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The sherwood value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Sherwood(float hm, float l, float d)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_sherwood_f32(hm, l, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the lewis number.</summary>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The lewis value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Lewis(double alpha, double d)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_lewis(alpha, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the lewis number.</summary>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The lewis value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Lewis(float alpha, float d)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_lewis_f32(alpha, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the mass peclet number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The mass peclet value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double MassPeclet(double v, double l, double d)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_mass_peclet(v, l, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the mass peclet number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The mass peclet value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float MassPeclet(float v, float l, float d)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_mass_peclet_f32(v, l, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the grashof number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="beta">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The grashof value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Grashof(double g, double beta, double dt, double l, double nu)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_grashof(g, beta, dt, l, nu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the grashof number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="beta">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The grashof value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Grashof(float g, float beta, float dt, float l, float nu)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_grashof_f32(g, beta, dt, l, nu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the rayleigh number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="beta">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The rayleigh value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Rayleigh(double g, double beta, double dt, double l, double nu, double alpha)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_rayleigh(g, beta, dt, l, nu, alpha, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the rayleigh number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="beta">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The rayleigh value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Rayleigh(float g, float beta, float dt, float l, float nu, float alpha)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_rayleigh_f32(g, beta, dt, l, nu, alpha, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the richardson number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="beta">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The richardson value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Richardson(double g, double beta, double dt, double l, double v)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_richardson(g, beta, dt, l, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the richardson number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="beta">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The richardson value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Richardson(float g, float beta, float dt, float l, float v)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_richardson_f32(g, beta, dt, l, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the eckert number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The eckert value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Eckert(double v, double cp, double dt)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_eckert(v, cp, dt, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the eckert number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The eckert value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Eckert(float v, float cp, float dt)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_eckert_f32(v, cp, dt, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the archimedes number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="drho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The archimedes value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Archimedes(double rho, double drho, double g, double l, double mu)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_archimedes(rho, drho, g, l, mu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the archimedes number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="drho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The archimedes value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Archimedes(float rho, float drho, float g, float l, float mu)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_archimedes_f32(rho, drho, g, l, mu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the galilei number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The galilei value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Galilei(double g, double l, double nu)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_galilei(g, l, nu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the galilei number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The galilei value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Galilei(float g, float l, float nu)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_galilei_f32(g, l, nu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the morton number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="drho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The morton value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Morton(double g, double mu, double drho, double rho, double sigma)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_morton(g, mu, drho, rho, sigma, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the morton number.</summary>
    /// <param name="g">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="drho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The morton value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Morton(float g, float mu, float drho, float rho, float sigma)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_morton_f32(g, mu, drho, rho, sigma, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the ohnesorge number.</summary>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The ohnesorge value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Ohnesorge(double mu, double rho, double sigma, double l)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_ohnesorge(mu, rho, sigma, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the ohnesorge number.</summary>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigma">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The ohnesorge value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Ohnesorge(float mu, float rho, float sigma, float l)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_ohnesorge_f32(mu, rho, sigma, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the dean number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dc">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The dean value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Dean(double rho, double v, double d, double mu, double dc)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_dean(rho, v, d, mu, dc, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the dean number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dc">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The dean value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Dean(float rho, float v, float d, float mu, float dc)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_dean_f32(rho, v, d, mu, dc, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the rossby number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="f">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The rossby value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Rossby(double v, double f, double l)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_rossby(v, f, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the rossby number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="f">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The rossby value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Rossby(float v, float f, float l)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_rossby_f32(v, f, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the ekman number.</summary>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="f">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The ekman value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Ekman(double nu, double f, double l)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_ekman(nu, f, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the ekman number.</summary>
    /// <param name="nu">An input of the number; see the page for its unit and rule.</param>
    /// <param name="f">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The ekman value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Ekman(float nu, float f, float l)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_ekman_f32(nu, f, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the cauchy number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="kBulk">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The cauchy value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Cauchy(double rho, double v, double kBulk)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_cauchy(rho, v, kBulk, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the cauchy number.</summary>
    /// <param name="rho">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="kBulk">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The cauchy value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Cauchy(float rho, float v, float kBulk)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_cauchy_f32(rho, v, kBulk, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the stokes number number.</summary>
    /// <param name="tau">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The stokes number value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double StokesNumber(double tau, double v, double l)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_stokes_number(tau, v, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the stokes number number.</summary>
    /// <param name="tau">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The stokes number value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float StokesNumber(float tau, float v, float l)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_stokes_number_f32(tau, v, l, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the hartmann number.</summary>
    /// <param name="b">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigmaE">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The hartmann value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Hartmann(double b, double l, double sigmaE, double mu)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_hartmann(b, l, sigmaE, mu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the hartmann number.</summary>
    /// <param name="b">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="sigmaE">An input of the number; see the page for its unit and rule.</param>
    /// <param name="mu">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The hartmann value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Hartmann(float b, float l, float sigmaE, float mu)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_hartmann_f32(b, l, sigmaE, mu, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the jakob number.</summary>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="hFg">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The jakob value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Jakob(double cp, double dt, double hFg)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_jakob(cp, dt, hFg, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the jakob number.</summary>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="hFg">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The jakob value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Jakob(float cp, float dt, float hFg)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_jakob_f32(cp, dt, hFg, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the stefan number.</summary>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="lF">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The stefan value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Stefan(double cp, double dt, double lF)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_stefan(cp, dt, lF, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the stefan number.</summary>
    /// <param name="cp">An input of the number; see the page for its unit and rule.</param>
    /// <param name="dt">An input of the number; see the page for its unit and rule.</param>
    /// <param name="lF">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The stefan value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Stefan(float cp, float dt, float lF)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_stefan_f32(cp, dt, lF, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the graetz number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <param name="x">An input of the number; see the page for its unit and rule.</param>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The graetz value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Graetz(double v, double d, double x, double alpha)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_graetz(v, d, x, alpha, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the graetz number.</summary>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <param name="x">An input of the number; see the page for its unit and rule.</param>
    /// <param name="alpha">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The graetz value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Graetz(float v, float d, float x, float alpha)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_graetz_f32(v, d, x, alpha, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the boiling number.</summary>
    /// <param name="q">An input of the number; see the page for its unit and rule.</param>
    /// <param name="massFlux">An input of the number; see the page for its unit and rule.</param>
    /// <param name="hFg">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The boiling value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Boiling(double q, double massFlux, double hFg)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_boiling(q, massFlux, hFg, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the boiling number.</summary>
    /// <param name="q">An input of the number; see the page for its unit and rule.</param>
    /// <param name="massFlux">An input of the number; see the page for its unit and rule.</param>
    /// <param name="hFg">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The boiling value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Boiling(float q, float massFlux, float hFg)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_boiling_f32(q, massFlux, hFg, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the damkohler number.</summary>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The damkohler value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double Damkohler(double k, double l, double v)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_damkohler(k, l, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the damkohler number.</summary>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The damkohler value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float Damkohler(float k, float l, float v)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_damkohler_f32(k, l, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the thiele modulus number.</summary>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The thiele modulus value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double ThieleModulus(double l, double k, double d)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_thiele_modulus(l, k, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the thiele modulus number.</summary>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="k">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The thiele modulus value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float ThieleModulus(float l, float k, float d)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_thiele_modulus_f32(l, k, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the mass stanton number.</summary>
    /// <param name="hm">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The mass stanton value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double MassStanton(double hm, double v)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_mass_stanton(hm, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the mass stanton number.</summary>
    /// <param name="hm">An input of the number; see the page for its unit and rule.</param>
    /// <param name="v">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The mass stanton value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float MassStanton(float hm, float v)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_mass_stanton_f32(hm, v, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the mass biot number.</summary>
    /// <param name="hm">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The mass biot value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static double MassBiot(double hm, double l, double d)
    {
        double result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_mass_biot(hm, l, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }

    /// <summary>Calculates the mass biot number.</summary>
    /// <param name="hm">An input of the number; see the page for its unit and rule.</param>
    /// <param name="l">An input of the number; see the page for its unit and rule.</param>
    /// <param name="d">An input of the number; see the page for its unit and rule.</param>
    /// <returns>The mass biot value.</returns>
    /// <exception cref="DimensionalException">An input breaks its rule, or the result overflows.</exception>
    public static float MassBiot(float hm, float l, float d)
    {
        float result;
        ErrorDetail detail = default;
        int code = Native.rm_dimensional_mass_biot_f32(hm, l, d, &result, &detail);
        Native.Check(code, &detail);
        return result;
    }
}
