namespace RiceMath.Dimensional;

/// <summary>The dimensionless numbers of engineering, in double and single precision.</summary>
public static unsafe partial class Dimensional
{
    /// <summary>Calculates the reynolds number.</summary>
    public static double Reynolds(double rho, double v, double l, double mu)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_reynolds(rho, v, l, mu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the reynolds number.</summary>
    public static float Reynolds(float rho, float v, float l, float mu)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_reynolds_f32(rho, v, l, mu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the reynolds kinematic number.</summary>
    public static double ReynoldsKinematic(double v, double l, double nu)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_reynolds_kinematic(v, l, nu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the reynolds kinematic number.</summary>
    public static float ReynoldsKinematic(float v, float l, float nu)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_reynolds_kinematic_f32(v, l, nu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the mach number.</summary>
    public static double Mach(double v, double c)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_mach(v, c, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the mach number.</summary>
    public static float Mach(float v, float c)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_mach_f32(v, c, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the froude number.</summary>
    public static double Froude(double v, double g, double l)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_froude(v, g, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the froude number.</summary>
    public static float Froude(float v, float g, float l)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_froude_f32(v, g, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the euler number.</summary>
    public static double Euler(double dp, double rho, double v)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_euler(dp, rho, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the euler number.</summary>
    public static float Euler(float dp, float rho, float v)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_euler_f32(dp, rho, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the strouhal number.</summary>
    public static double Strouhal(double f, double l, double v)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_strouhal(f, l, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the strouhal number.</summary>
    public static float Strouhal(float f, float l, float v)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_strouhal_f32(f, l, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the knudsen number.</summary>
    public static double Knudsen(double lambda, double l)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_knudsen(lambda, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the knudsen number.</summary>
    public static float Knudsen(float lambda, float l)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_knudsen_f32(lambda, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the weber number.</summary>
    public static double Weber(double rho, double v, double l, double sigma)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_weber(rho, v, l, sigma, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the weber number.</summary>
    public static float Weber(float rho, float v, float l, float sigma)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_weber_f32(rho, v, l, sigma, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the capillary number.</summary>
    public static double Capillary(double mu, double v, double sigma)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_capillary(mu, v, sigma, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the capillary number.</summary>
    public static float Capillary(float mu, float v, float sigma)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_capillary_f32(mu, v, sigma, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the bond number.</summary>
    public static double Bond(double drho, double g, double l, double sigma)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_bond(drho, g, l, sigma, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the bond number.</summary>
    public static float Bond(float drho, float g, float l, float sigma)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_bond_f32(drho, g, l, sigma, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the prandtl number.</summary>
    public static double Prandtl(double cp, double mu, double k)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_prandtl(cp, mu, k, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the prandtl number.</summary>
    public static float Prandtl(float cp, float mu, float k)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_prandtl_f32(cp, mu, k, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the nusselt number.</summary>
    public static double Nusselt(double h, double l, double k)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_nusselt(h, l, k, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the nusselt number.</summary>
    public static float Nusselt(float h, float l, float k)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_nusselt_f32(h, l, k, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the biot number.</summary>
    public static double Biot(double h, double l, double k)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_biot(h, l, k, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the biot number.</summary>
    public static float Biot(float h, float l, float k)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_biot_f32(h, l, k, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the peclet number.</summary>
    public static double Peclet(double v, double l, double alpha)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_peclet(v, l, alpha, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the peclet number.</summary>
    public static float Peclet(float v, float l, float alpha)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_peclet_f32(v, l, alpha, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the stanton number.</summary>
    public static double Stanton(double h, double rho, double v, double cp)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_stanton(h, rho, v, cp, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the stanton number.</summary>
    public static float Stanton(float h, float rho, float v, float cp)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_stanton_f32(h, rho, v, cp, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the fourier number.</summary>
    public static double Fourier(double alpha, double t, double l)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_fourier(alpha, t, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the fourier number.</summary>
    public static float Fourier(float alpha, float t, float l)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_fourier_f32(alpha, t, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the schmidt number.</summary>
    public static double Schmidt(double nu, double d)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_schmidt(nu, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the schmidt number.</summary>
    public static float Schmidt(float nu, float d)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_schmidt_f32(nu, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the sherwood number.</summary>
    public static double Sherwood(double hm, double l, double d)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_sherwood(hm, l, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the sherwood number.</summary>
    public static float Sherwood(float hm, float l, float d)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_sherwood_f32(hm, l, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the lewis number.</summary>
    public static double Lewis(double alpha, double d)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_lewis(alpha, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the lewis number.</summary>
    public static float Lewis(float alpha, float d)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_lewis_f32(alpha, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the mass peclet number.</summary>
    public static double MassPeclet(double v, double l, double d)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_mass_peclet(v, l, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the mass peclet number.</summary>
    public static float MassPeclet(float v, float l, float d)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_mass_peclet_f32(v, l, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the grashof number.</summary>
    public static double Grashof(double g, double beta, double dt, double l, double nu)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_grashof(g, beta, dt, l, nu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the grashof number.</summary>
    public static float Grashof(float g, float beta, float dt, float l, float nu)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_grashof_f32(g, beta, dt, l, nu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the rayleigh number.</summary>
    public static double Rayleigh(double g, double beta, double dt, double l, double nu, double alpha)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_rayleigh(g, beta, dt, l, nu, alpha, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the rayleigh number.</summary>
    public static float Rayleigh(float g, float beta, float dt, float l, float nu, float alpha)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_rayleigh_f32(g, beta, dt, l, nu, alpha, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the richardson number.</summary>
    public static double Richardson(double g, double beta, double dt, double l, double v)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_richardson(g, beta, dt, l, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the richardson number.</summary>
    public static float Richardson(float g, float beta, float dt, float l, float v)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_richardson_f32(g, beta, dt, l, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the eckert number.</summary>
    public static double Eckert(double v, double cp, double dt)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_eckert(v, cp, dt, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the eckert number.</summary>
    public static float Eckert(float v, float cp, float dt)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_eckert_f32(v, cp, dt, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the archimedes number.</summary>
    public static double Archimedes(double rho, double drho, double g, double l, double mu)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_archimedes(rho, drho, g, l, mu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the archimedes number.</summary>
    public static float Archimedes(float rho, float drho, float g, float l, float mu)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_archimedes_f32(rho, drho, g, l, mu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the galilei number.</summary>
    public static double Galilei(double g, double l, double nu)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_galilei(g, l, nu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the galilei number.</summary>
    public static float Galilei(float g, float l, float nu)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_galilei_f32(g, l, nu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the morton number.</summary>
    public static double Morton(double g, double mu, double drho, double rho, double sigma)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_morton(g, mu, drho, rho, sigma, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the morton number.</summary>
    public static float Morton(float g, float mu, float drho, float rho, float sigma)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_morton_f32(g, mu, drho, rho, sigma, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the ohnesorge number.</summary>
    public static double Ohnesorge(double mu, double rho, double sigma, double l)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_ohnesorge(mu, rho, sigma, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the ohnesorge number.</summary>
    public static float Ohnesorge(float mu, float rho, float sigma, float l)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_ohnesorge_f32(mu, rho, sigma, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the dean number.</summary>
    public static double Dean(double rho, double v, double d, double mu, double dc)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_dean(rho, v, d, mu, dc, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the dean number.</summary>
    public static float Dean(float rho, float v, float d, float mu, float dc)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_dean_f32(rho, v, d, mu, dc, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the rossby number.</summary>
    public static double Rossby(double v, double f, double l)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_rossby(v, f, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the rossby number.</summary>
    public static float Rossby(float v, float f, float l)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_rossby_f32(v, f, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the ekman number.</summary>
    public static double Ekman(double nu, double f, double l)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_ekman(nu, f, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the ekman number.</summary>
    public static float Ekman(float nu, float f, float l)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_ekman_f32(nu, f, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the cauchy number.</summary>
    public static double Cauchy(double rho, double v, double kBulk)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_cauchy(rho, v, kBulk, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the cauchy number.</summary>
    public static float Cauchy(float rho, float v, float kBulk)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_cauchy_f32(rho, v, kBulk, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the stokes number number.</summary>
    public static double StokesNumber(double tau, double v, double l)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_stokes_number(tau, v, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the stokes number number.</summary>
    public static float StokesNumber(float tau, float v, float l)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_stokes_number_f32(tau, v, l, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the hartmann number.</summary>
    public static double Hartmann(double b, double l, double sigmaE, double mu)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_hartmann(b, l, sigmaE, mu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the hartmann number.</summary>
    public static float Hartmann(float b, float l, float sigmaE, float mu)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_hartmann_f32(b, l, sigmaE, mu, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the jakob number.</summary>
    public static double Jakob(double cp, double dt, double hFg)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_jakob(cp, dt, hFg, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the jakob number.</summary>
    public static float Jakob(float cp, float dt, float hFg)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_jakob_f32(cp, dt, hFg, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the stefan number.</summary>
    public static double Stefan(double cp, double dt, double lF)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_stefan(cp, dt, lF, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the stefan number.</summary>
    public static float Stefan(float cp, float dt, float lF)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_stefan_f32(cp, dt, lF, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the graetz number.</summary>
    public static double Graetz(double v, double d, double x, double alpha)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_graetz(v, d, x, alpha, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the graetz number.</summary>
    public static float Graetz(float v, float d, float x, float alpha)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_graetz_f32(v, d, x, alpha, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the boiling number.</summary>
    public static double Boiling(double q, double massFlux, double hFg)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_boiling(q, massFlux, hFg, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the boiling number.</summary>
    public static float Boiling(float q, float massFlux, float hFg)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_boiling_f32(q, massFlux, hFg, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the damkohler number.</summary>
    public static double Damkohler(double k, double l, double v)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_damkohler(k, l, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the damkohler number.</summary>
    public static float Damkohler(float k, float l, float v)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_damkohler_f32(k, l, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the thiele modulus number.</summary>
    public static double ThieleModulus(double l, double k, double d)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_thiele_modulus(l, k, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the thiele modulus number.</summary>
    public static float ThieleModulus(float l, float k, float d)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_thiele_modulus_f32(l, k, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the mass stanton number.</summary>
    public static double MassStanton(double hm, double v)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_mass_stanton(hm, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the mass stanton number.</summary>
    public static float MassStanton(float hm, float v)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_mass_stanton_f32(hm, v, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the mass biot number.</summary>
    public static double MassBiot(double hm, double l, double d)
    {
        double res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_mass_biot(hm, l, d, &res, &det), &det);
        return res;
    }

    /// <summary>Calculates the mass biot number.</summary>
    public static float MassBiot(float hm, float l, float d)
    {
        float res;
        ErrorDetail det = default;
        Native.Check(Native.rm_dimensional_mass_biot_f32(hm, l, d, &res, &det), &det);
        return res;
    }
}
