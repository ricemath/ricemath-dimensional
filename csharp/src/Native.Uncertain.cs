using System.Runtime.InteropServices;

namespace RiceMath.Dimensional;

internal static unsafe partial class Native
{
    [LibraryImport(Library)] internal static partial int rm_dimensional_reynolds_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_reynolds_kinematic_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_mach_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_froude_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_euler_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_strouhal_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_knudsen_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_weber_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_capillary_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_bond_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_prandtl_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_nusselt_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_biot_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_peclet_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_stanton_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_fourier_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_schmidt_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_sherwood_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_lewis_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_mass_peclet_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_grashof_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_rayleigh_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_richardson_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_eckert_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_archimedes_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_galilei_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_morton_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_ohnesorge_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_dean_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_rossby_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_ekman_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_cauchy_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_stokes_number_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_hartmann_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_jakob_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_stefan_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_graetz_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_boiling_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_damkohler_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_thiele_modulus_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_mass_stanton_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
    [LibraryImport(Library)] internal static partial int rm_dimensional_mass_biot_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);
}
