using System.Runtime.InteropServices;

namespace RiceMath.Dimensional;

internal static unsafe partial class Native
{
    [LibraryImport(Library)]
    internal static partial int rm_dimensional_reynolds(double rho, double v, double l, double mu, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_reynolds_f32(float rho, float v, float l, float mu, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_reynolds_kinematic(double v, double l, double nu, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_reynolds_kinematic_f32(float v, float l, float nu, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_mach(double v, double c, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_mach_f32(float v, float c, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_froude(double v, double g, double l, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_froude_f32(float v, float g, float l, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_euler(double dp, double rho, double v, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_euler_f32(float dp, float rho, float v, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_strouhal(double f, double l, double v, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_strouhal_f32(float f, float l, float v, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_knudsen(double lambda, double l, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_knudsen_f32(float lambda, float l, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_weber(double rho, double v, double l, double sigma, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_weber_f32(float rho, float v, float l, float sigma, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_capillary(double mu, double v, double sigma, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_capillary_f32(float mu, float v, float sigma, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_bond(double drho, double g, double l, double sigma, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_bond_f32(float drho, float g, float l, float sigma, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_prandtl(double cp, double mu, double k, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_prandtl_f32(float cp, float mu, float k, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_nusselt(double h, double l, double k, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_nusselt_f32(float h, float l, float k, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_biot(double h, double l, double k, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_biot_f32(float h, float l, float k, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_peclet(double v, double l, double alpha, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_peclet_f32(float v, float l, float alpha, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_stanton(double h, double rho, double v, double cp, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_stanton_f32(float h, float rho, float v, float cp, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_fourier(double alpha, double t, double l, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_fourier_f32(float alpha, float t, float l, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_schmidt(double nu, double d, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_schmidt_f32(float nu, float d, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_sherwood(double hm, double l, double d, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_sherwood_f32(float hm, float l, float d, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_lewis(double alpha, double d, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_lewis_f32(float alpha, float d, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_mass_peclet(double v, double l, double d, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_mass_peclet_f32(float v, float l, float d, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_grashof(double g, double beta, double dt, double l, double nu, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_grashof_f32(float g, float beta, float dt, float l, float nu, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rayleigh(double g, double beta, double dt, double l, double nu, double alpha, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rayleigh_f32(float g, float beta, float dt, float l, float nu, float alpha, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_richardson(double g, double beta, double dt, double l, double v, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_richardson_f32(float g, float beta, float dt, float l, float v, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_eckert(double v, double cp, double dt, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_eckert_f32(float v, float cp, float dt, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_archimedes(double rho, double drho, double g, double l, double mu, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_archimedes_f32(float rho, float drho, float g, float l, float mu, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_galilei(double g, double l, double nu, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_galilei_f32(float g, float l, float nu, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_morton(double g, double mu, double drho, double rho, double sigma, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_morton_f32(float g, float mu, float drho, float rho, float sigma, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_ohnesorge(double mu, double rho, double sigma, double l, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_ohnesorge_f32(float mu, float rho, float sigma, float l, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_dean(double rho, double v, double d, double mu, double dc, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_dean_f32(float rho, float v, float d, float mu, float dc, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rossby(double v, double f, double l, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_rossby_f32(float v, float f, float l, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_ekman(double nu, double f, double l, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_ekman_f32(float nu, float f, float l, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_cauchy(double rho, double v, double kBulk, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_cauchy_f32(float rho, float v, float kBulk, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_stokes_number(double tau, double v, double l, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_stokes_number_f32(float tau, float v, float l, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_hartmann(double b, double l, double sigmaE, double mu, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_hartmann_f32(float b, float l, float sigmaE, float mu, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_jakob(double cp, double dt, double hFg, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_jakob_f32(float cp, float dt, float hFg, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_stefan(double cp, double dt, double lF, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_stefan_f32(float cp, float dt, float lF, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_graetz(double v, double d, double x, double alpha, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_graetz_f32(float v, float d, float x, float alpha, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_boiling(double q, double massFlux, double hFg, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_boiling_f32(float q, float massFlux, float hFg, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_damkohler(double k, double l, double v, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_damkohler_f32(float k, float l, float v, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_thiele_modulus(double l, double k, double d, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_thiele_modulus_f32(float l, float k, float d, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_mass_stanton(double hm, double v, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_mass_stanton_f32(float hm, float v, float* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_mass_biot(double hm, double l, double d, double* result, ErrorDetail* detail);

    [LibraryImport(Library)]
    internal static partial int rm_dimensional_mass_biot_f32(float hm, float l, float d, float* result, ErrorDetail* detail);
}
