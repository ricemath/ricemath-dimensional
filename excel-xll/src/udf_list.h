#ifndef TYPE_TWO
#define TYPE_RATIONAL "QBB$"
#define TYPE_EXACT2 "QQQ$"
#define TYPE_EXACT1 "QQ$"
#define TYPE_POWER "QQB$"
#define TYPE_VERSION "Q$"
#define TYPE_TWO "QBB$"
#define TYPE_THREE "QBBB$"
#define TYPE_FOUR "QBBBB$"
#define TYPE_LIST "QQ$"
#define TYPE_LIST2 "QQQ$"
#define TYPE_FORMAT "QQB$"
#define TYPE_TEXT "QQ$"
#define TYPE_SIM "QQQ$"
#define TYPE_PROTO "QQQQB$"
#endif
ROW(catalog, CATALOG, CATALOG, "Return the count of named dimensionless numbers (dimensionless integer).")
ROW(find, FIND, FIND, "Find the zero-based index of a named dimensionless number. symbol: case-sensitive, unitless, exact match including spaces.")
ROW(grashof, GRASHOF, FIVE, "Compute the Grashof number comparing thermal buoyancy with viscosity. g: m/s^2; beta: 1/K; dt: K; l: m; nu: m^2/s.")
ROW(rayleigh, RAYLEIGH, SIX, "Compute the Rayleigh number including viscous and thermal diffusion. g: m/s^2; beta: 1/K; dt: K; l: m; nu,alpha: m^2/s.")
ROW(richardson, RICHARDSON, FIVE, "richardson: dimensionless result. g: m/s^2; beta: 1/K; dt: K; l: m; v: m/s.")
ROW(eckert, ECKERT, THREE, "eckert: dimensionless result. v: m/s; cp: J/(kg K); dt: K.")
ROW(reynolds, REYNOLDS, FOUR, "reynolds: dimensionless result. rho: kg/m^3; v: m/s; l: m; mu: Pa s.")
ROW(reynolds_kinematic, REYNOLDS_KINEMATIC, THREE, "reynolds_kinematic: dimensionless result. v: m/s; l: m; nu: m^2/s.")
ROW(mach, MACH, TWO, "mach: dimensionless result. v: m/s; c: m/s.")
ROW(froude, FROUDE, THREE, "froude: dimensionless result. v: m/s; g: m/s^2; l: m.")
ROW(euler, EULER, THREE, "euler: dimensionless result. dp: Pa; rho: kg/m^3; v: m/s.")
ROW(strouhal, STROUHAL, THREE, "strouhal: dimensionless result. f: 1/s; l: m; v: m/s.")
ROW(knudsen, KNUDSEN, TWO, "knudsen: dimensionless result. lambda: m; l: m.")
ROW(weber, WEBER, FOUR, "weber: dimensionless result. rho: kg/m^3; v: m/s; l: m; sigma: N/m.")
ROW(capillary, CAPILLARY, THREE, "capillary: dimensionless result. mu: Pa s; v: m/s; sigma: N/m.")
ROW(bond, BOND, FOUR, "bond: dimensionless result. drho: kg/m^3; g: m/s^2; l: m; sigma: N/m.")
ROW(archimedes, ARCHIMEDES, FIVE, "archimedes: dimensionless result. rho: kg/m^3; drho: kg/m^3; g: m/s^2; l: m; mu: Pa s.")
ROW(galilei, GALILEI, THREE, "galilei: dimensionless result. g: m/s^2; l: m; nu: m^2/s.")
ROW(morton, MORTON, FIVE, "morton: dimensionless result. g: m/s^2; mu: Pa s; drho: kg/m^3; rho: kg/m^3; sigma: N/m.")
ROW(ohnesorge, OHNESORGE, FOUR, "ohnesorge: dimensionless result. mu: Pa s; rho: kg/m^3; sigma: N/m; l: m.")
ROW(dean, DEAN, FIVE, "dean: dimensionless result. rho: kg/m^3; v: m/s; d: m; mu: Pa s; dc: m.")
ROW(rossby, ROSSBY, THREE, "rossby: dimensionless result. v: m/s; f: 1/s; l: m.")
ROW(ekman, EKMAN, THREE, "ekman: dimensionless result. nu: m^2/s; f: 1/s; l: m.")
ROW(cauchy, CAUCHY, THREE, "cauchy: dimensionless result. rho: kg/m^3; v: m/s; k_bulk: Pa.")
ROW(stokes_number, STOKES_NUMBER, THREE, "stokes_number: dimensionless result. tau: s; v: m/s; l: m.")
ROW(hartmann, HARTMANN, FOUR, "hartmann: dimensionless result. b: T; l: m; sigma_e: S/m; mu: Pa s.")
ROW(prandtl, PRANDTL, THREE, "prandtl: dimensionless result. cp: J/(kg K); mu: Pa s; k: W/(m K).")
ROW(nusselt, NUSSELT, THREE, "nusselt: dimensionless result. h: W/(m^2 K); l: m; k: W/(m K).")
ROW(biot, BIOT, THREE, "biot: dimensionless result. h: W/(m^2 K); l: m; k: W/(m K).")
ROW(peclet, PECLET, THREE, "peclet: dimensionless result. v: m/s; l: m; alpha: m^2/s.")
ROW(stanton, STANTON, FOUR, "stanton: dimensionless result. h: W/(m^2 K); rho: kg/m^3; v: m/s; cp: J/(kg K).")
ROW(fourier, FOURIER, THREE, "fourier: dimensionless result. alpha: m^2/s; t: s; l: m.")
ROW(jakob, JAKOB, THREE, "jakob: dimensionless result. cp: J/(kg K); dt: K; h_fg: J/kg.")
ROW(stefan, STEFAN, THREE, "stefan: dimensionless result. cp: J/(kg K); dt: K; l_f: J/kg.")
ROW(graetz, GRAETZ, FOUR, "graetz: dimensionless result. v: m/s; d: m; x: m; alpha: m^2/s.")
ROW(boiling, BOILING, THREE, "boiling: dimensionless result. q: W/m^2; mass_flux: kg/(m^2 s); h_fg: J/kg.")
ROW(schmidt, SCHMIDT, TWO, "schmidt: dimensionless result. nu: m^2/s; d: m^2/s.")
ROW(sherwood, SHERWOOD, THREE, "sherwood: dimensionless result. hm: m/s; l: m; d: m^2/s.")
ROW(lewis, LEWIS, TWO, "lewis: dimensionless result. alpha: m^2/s; d: m^2/s.")
ROW(mass_peclet, MASS_PECLET, THREE, "mass_peclet: dimensionless result. v: m/s; l: m; d: m^2/s.")
ROW(damkohler, DAMKOHLER, THREE, "damkohler: dimensionless result. k: 1/s; l: m; v: m/s.")
ROW(thiele_modulus, THIELE_MODULUS, THREE, "thiele_modulus: dimensionless result. l: m; k: 1/s; d: m^2/s.")
ROW(mass_stanton, MASS_STANTON, TWO, "mass_stanton: dimensionless result. hm: m/s; v: m/s.")
ROW(mass_biot, MASS_BIOT, THREE, "mass_biot: dimensionless result. hm: m/s; l: m; d: m^2/s.")
ROW(rank, RANK, LIST, "Dimensions: rows of seven integer SI exponents; dimensionless rank.")
ROW(product_dimension, PRODUCT_DIMENSION, LIST2, "Dimensions: rows of seven SI exponents; integer powers; result: seven SI exponents.")
ROW(format_dimension, FORMAT_DIMENSION, FORMAT, "Seven integer SI exponents; text capacity in UTF-8 bytes (excluding terminator); result: dimension text.")
ROW(parse_dimension, PARSE_DIMENSION, TEXT, "Dimension text in SI base symbols; result: seven integer SI exponents.")
ROW(nullspace_basis, NULLSPACE_BASIS, LIST, "Dimensions: rows of seven integer SI exponents; flattened integer basis, row by row.")
ROW(default_repeating, DEFAULT_REPEATING, LIST, "Dimensions: rows of seven integer SI exponents; zero-based variable indices.")
ROW(repeating_by_preference, REPEATING_BY_PREFERENCE, LIST2, "Dimensions: rows of seven SI exponents; preferred zero-based indices; result: indices.")
ROW(is_repeating_set, IS_REPEATING_SET, LIST2, "Dimensions: rows of seven SI exponents; zero-based repeating indices; result: 0 or 1.")
ROW(pi_groups, PI_GROUPS, LIST2, "Dimensions: rows of seven SI exponents; repeating indices; flattened numerator,denominator pairs.")
ROW(pi_value, PI_VALUE, SIM, "Group: numerator,denominator pairs; values in coherent SI units; dimensionless result.")
ROW(prototype_value, PROTOTYPE_VALUE, PROTO, "Group: numerator,denominator pairs; model and prototype in coherent SI units; zero-based unknown index.")
ROW(dimension_product, DIMENSION_PRODUCT, EXACT2, "Two dimensions of seven i32 exponents; result: seven exponents.")
ROW(dimension_quotient, DIMENSION_QUOTIENT, EXACT2, "Two dimensions of seven i32 exponents; result: seven exponents.")
ROW(dimension_power, DIMENSION_POWER, POWER, "Seven i32 exponents and an i32 power; result: seven exponents.")
ROW(echelon_form, ECHELON_FORM, EXACT1, "Dimensions: rows of seven exponents (1 to 16 variables, +/-16); result: rank, variable count, seven pivots, then seven rows of numerator,denominator pairs.")
ROW(rational_new, RATIONAL_NEW, RATIONAL, "Integer numerator and nonzero denominator; result: reduced numerator,denominator pair.")
ROW(rational_checked_neg, RATIONAL_CHECKED_NEG, EXACT1, "A numerator,denominator pair; result: its reduced negation.")
ROW(rational_checked_add, RATIONAL_CHECKED_ADD, EXACT2, "Two numerator,denominator pairs; result: reduced numerator,denominator pair.")
ROW(rational_checked_sub, RATIONAL_CHECKED_SUB, EXACT2, "Two numerator,denominator pairs; result: reduced numerator,denominator pair.")
ROW(rational_checked_mul, RATIONAL_CHECKED_MUL, EXACT2, "Two numerator,denominator pairs; result: reduced numerator,denominator pair.")
ROW(rational_checked_div, RATIONAL_CHECKED_DIV, EXACT2, "Two numerator,denominator pairs; result: reduced numerator,denominator pair.")
ROW(version, VERSION, VERSION, "Return the C library version as text.")
