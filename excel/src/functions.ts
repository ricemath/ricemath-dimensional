import { DimensionalError, STATUS } from "../../wasm/js/dimensional.js";
import { call, engine } from "./engine.ts";

/**
 * Return the count of named dimensionless numbers.
 * @customfunction CATALOG
 * @returns Count (dimensionless integer).
 */
export function catalog(): number {
  return call(() => engine().f64.catalog());
}

/**
 * Find the zero-based index of a named dimensionless number.
 * @customfunction FIND
 * @param symbol Case-sensitive catalog symbol (unitless; exact match, including spaces).
 * @returns Catalog index (dimensionless integer).
 */
export function find(symbol: string): number {
  return call(() => engine().f64.find(symbol));
}

/**
 * Compute the Grashof number comparing thermal buoyancy with viscosity.
 * @customfunction GRASHOF
 * @param g Gravity (m/s²; finite, greater than 0).
 * @param beta Expansion coefficient (K⁻¹; finite, any sign or zero).
 * @param dt Temperature difference (K; finite, any sign or zero).
 * @param l Length (m; finite, greater than 0).
 * @param nu Kinematic viscosity (m²/s; finite, greater than 0).
 * @returns Grashof number (dimensionless).
 */
export function grashof(g: number, beta: number, dt: number, l: number, nu: number): number {
  return call(() => engine().f64.grashof(g, beta, dt, l, nu));
}

/**
 * Compute the Rayleigh number including viscous and thermal diffusion.
 * @customfunction RAYLEIGH
 * @param g Gravity (m/s²; finite, greater than 0).
 * @param beta Expansion coefficient (K⁻¹; finite, any sign or zero).
 * @param dt Temperature difference (K; finite, any sign or zero).
 * @param l Length (m; finite, greater than 0).
 * @param nu Kinematic viscosity (m²/s; finite, greater than 0).
 * @param alpha Thermal diffusivity (m²/s; finite, greater than 0).
 * @returns Rayleigh number (dimensionless).
 */
export function rayleigh(
  g: number,
  beta: number,
  dt: number,
  l: number,
  nu: number,
  alpha: number,
): number {
  return call(() => engine().f64.rayleigh(g, beta, dt, l, nu, alpha));
}
/** Compute the Richardson number.
 * @customfunction RICHARDSON
 * @param g Gravity (m/s²; finite, greater than 0).
 * @param beta Expansion coefficient (K⁻¹; finite, any sign or zero).
 * @param dt Temperature difference (K; finite, any sign or zero).
 * @param l Length (m; finite, greater than 0).
 * @param v Speed (m/s; finite, greater than 0).
 * @returns Richardson number (dimensionless). */
export function richardson(g: number, beta: number, dt: number, l: number, v: number): number {
  return call(() => engine().f64.richardson(g, beta, dt, l, v));
}
/** Compute the Eckert number.
 * @customfunction ECKERT
 * @param v Speed (m/s; finite, not negative).
 * @param cp Specific heat (J/(kg K); finite, greater than 0).
 * @param dt Temperature difference (K; finite, any sign, not 0).
 * @returns Eckert number (dimensionless). */
export function eckert(v: number, cp: number, dt: number): number {
  return call(() => engine().f64.eckert(v, cp, dt));
}
/** Compute the Reynolds number.
 * @customfunction REYNOLDS
 * @param rho Density (kg/m³; finite, greater than 0).
 * @param v Speed (m/s; finite, not negative).
 * @param l Length (m; finite, greater than 0).
 * @param mu Dynamic viscosity (Pa s; finite, greater than 0).
 * @returns Reynolds number (dimensionless). */
export function reynolds(rho: number, v: number, l: number, mu: number): number {
  return call(() => engine().f64.reynolds(rho, v, l, mu));
}
/** Compute the Reynolds number from kinematic viscosity.
 * @customfunction REYNOLDS_KINEMATIC
 * @param v Speed (m/s; finite, not negative).
 * @param l Length (m; finite, greater than 0).
 * @param nu Kinematic viscosity (m²/s; finite, greater than 0).
 * @returns Reynolds number (dimensionless). */
export function reynolds_kinematic(v: number, l: number, nu: number): number {
  return call(() => engine().f64.reynoldsKinematic(v, l, nu));
}
/** Compute the Mach number.
 * @customfunction MACH
 * @param v Speed (m/s; finite, not negative).
 * @param c Sound speed (m/s; finite, greater than 0).
 * @returns Mach number (dimensionless). */
export function mach(v: number, c: number): number {
  return call(() => engine().f64.mach(v, c));
}
/** Compute the Froude number.
 * @customfunction FROUDE
 * @param v Speed (m/s; finite, not negative).
 * @param g Gravity (m/s²; finite, greater than 0).
 * @param l Length (m; finite, greater than 0).
 * @returns Froude number (dimensionless). */
export function froude(v: number, g: number, l: number): number {
  return call(() => engine().f64.froude(v, g, l));
}
/** Compute the Euler number.
 * @customfunction EULER
 * @param dp Pressure difference (Pa; finite, any sign or zero).
 * @param rho Density (kg/m³; finite, greater than 0).
 * @param v Speed (m/s; finite, greater than 0).
 * @returns Euler number (dimensionless). */
export function euler(dp: number, rho: number, v: number): number {
  return call(() => engine().f64.euler(dp, rho, v));
}
/** Compute the Strouhal number.
 * @customfunction STROUHAL
 * @param f Oscillation frequency (Hz; finite, not negative).
 * @param l Length (m; finite, greater than 0).
 * @param v Speed (m/s; finite, greater than 0).
 * @returns Strouhal number (dimensionless). */
export function strouhal(f: number, l: number, v: number): number {
  return call(() => engine().f64.strouhal(f, l, v));
}
/** Compute the Knudsen number.
 * @customfunction KNUDSEN
 * @param lambda Mean free path (m; finite, greater than 0).
 * @param l Length (m; finite, greater than 0).
 * @returns Knudsen number (dimensionless). */
export function knudsen(lambda: number, l: number): number {
  return call(() => engine().f64.knudsen(lambda, l));
}
/** Compute the Weber number.
 * @customfunction WEBER
 * @param rho Density (kg/m³; finite, greater than 0).
 * @param v Speed (m/s; finite, not negative).
 * @param l Length (m; finite, greater than 0).
 * @param sigma Surface tension (N/m; finite, greater than 0).
 * @returns Weber number (dimensionless). */
export function weber(rho: number, v: number, l: number, sigma: number): number {
  return call(() => engine().f64.weber(rho, v, l, sigma));
}
/** Compute the Capillary number.
 * @customfunction CAPILLARY
 * @param mu Dynamic viscosity (Pa s; finite, greater than 0).
 * @param v Speed (m/s; finite, not negative).
 * @param sigma Surface tension (N/m; finite, greater than 0).
 * @returns Capillary number (dimensionless). */
export function capillary(mu: number, v: number, sigma: number): number {
  return call(() => engine().f64.capillary(mu, v, sigma));
}
/** Compute the Bond number.
 * @customfunction BOND
 * @param drho Density difference (kg/m³; finite, any sign or zero).
 * @param g Gravity (m/s²; finite, greater than 0).
 * @param l Length (m; finite, greater than 0).
 * @param sigma Surface tension (N/m; finite, greater than 0).
 * @returns Bond number (dimensionless). */
export function bond(drho: number, g: number, l: number, sigma: number): number {
  return call(() => engine().f64.bond(drho, g, l, sigma));
}
/** Compute the Archimedes number.
 * @customfunction ARCHIMEDES
 * @param rho Density (kg/m³; finite, greater than 0).
 * @param drho Density difference (kg/m³; finite, any sign or zero).
 * @param g Gravity (m/s²; finite, greater than 0).
 * @param l Length (m; finite, greater than 0).
 * @param mu Dynamic viscosity (Pa s; finite, greater than 0).
 * @returns Archimedes number (dimensionless). */
export function archimedes(rho: number, drho: number, g: number, l: number, mu: number): number {
  return call(() => engine().f64.archimedes(rho, drho, g, l, mu));
}
/** Compute the Galilei number.
 * @customfunction GALILEI
 * @param g Gravity (m/s²; finite, greater than 0).
 * @param l Length (m; finite, greater than 0).
 * @param nu Kinematic viscosity (m²/s; finite, greater than 0).
 * @returns Galilei number (dimensionless). */
export function galilei(g: number, l: number, nu: number): number {
  return call(() => engine().f64.galilei(g, l, nu));
}
/** Compute the Morton number.
 * @customfunction MORTON
 * @param g Gravity (m/s²; finite, greater than 0).
 * @param mu Dynamic viscosity (Pa s; finite, not negative).
 * @param drho Density difference (kg/m³; finite, any sign or zero).
 * @param rho Density (kg/m³; finite, greater than 0).
 * @param sigma Surface tension (N/m; finite, greater than 0).
 * @returns Morton number (dimensionless). */
export function morton(g: number, mu: number, drho: number, rho: number, sigma: number): number {
  return call(() => engine().f64.morton(g, mu, drho, rho, sigma));
}
/** Compute the Ohnesorge number.
 * @customfunction OHNESORGE
 * @param mu Dynamic viscosity (Pa s; finite, not negative).
 * @param rho Density (kg/m³; finite, greater than 0).
 * @param sigma Surface tension (N/m; finite, greater than 0).
 * @param l Length (m; finite, greater than 0).
 * @returns Ohnesorge number (dimensionless). */
export function ohnesorge(mu: number, rho: number, sigma: number, l: number): number {
  return call(() => engine().f64.ohnesorge(mu, rho, sigma, l));
}
/** Compute the Dean number.
 * @customfunction DEAN
 * @param rho Density (kg/m³; finite, greater than 0).
 * @param v Speed (m/s; finite, not negative).
 * @param d Pipe diameter (m; finite, greater than 0).
 * @param mu Dynamic viscosity (Pa s; finite, greater than 0).
 * @param dc Coil diameter (m; finite, greater than 0).
 * @returns Dean number (dimensionless). */
export function dean(rho: number, v: number, d: number, mu: number, dc: number): number {
  return call(() => engine().f64.dean(rho, v, d, mu, dc));
}
/** Compute the Rossby number.
 * @customfunction ROSSBY
 * @param v Speed (m/s; finite, not negative).
 * @param f Coriolis parameter (rad/s; finite, greater than 0).
 * @param l Length (m; finite, greater than 0).
 * @returns Rossby number (dimensionless). */
export function rossby(v: number, f: number, l: number): number {
  return call(() => engine().f64.rossby(v, f, l));
}
/** Compute the Ekman number.
 * @customfunction EKMAN
 * @param nu Kinematic viscosity (m²/s; finite, not negative).
 * @param f Coriolis parameter (rad/s; finite, greater than 0).
 * @param l Length (m; finite, greater than 0).
 * @returns Ekman number (dimensionless). */
export function ekman(nu: number, f: number, l: number): number {
  return call(() => engine().f64.ekman(nu, f, l));
}
/** Compute the Cauchy number.
 * @customfunction CAUCHY
 * @param rho Density (kg/m³; finite, greater than 0).
 * @param v Speed (m/s; finite, not negative).
 * @param k_bulk Bulk modulus (Pa; finite, greater than 0).
 * @returns Cauchy number (dimensionless). */
export function cauchy(rho: number, v: number, k_bulk: number): number {
  return call(() => engine().f64.cauchy(rho, v, k_bulk));
}
/** Compute the Stokes number.
 * @customfunction STOKES_NUMBER
 * @param tau Particle relaxation time (s; finite, not negative).
 * @param v Speed (m/s; finite, not negative).
 * @param l Length (m; finite, greater than 0).
 * @returns Stokes number (dimensionless). */
export function stokes_number(tau: number, v: number, l: number): number {
  return call(() => engine().f64.stokesNumber(tau, v, l));
}
/** Compute the Hartmann number.
 * @customfunction HARTMANN
 * @param b Magnetic flux density (T; finite, not negative).
 * @param l Length (m; finite, greater than 0).
 * @param sigma_e Electrical conductivity (S/m; finite, not negative).
 * @param mu Dynamic viscosity (Pa s; finite, greater than 0).
 * @returns Hartmann number (dimensionless). */
export function hartmann(b: number, l: number, sigma_e: number, mu: number): number {
  return call(() => engine().f64.hartmann(b, l, sigma_e, mu));
}
/** Compute the Prandtl number.
 * @customfunction PRANDTL
 * @param cp Specific heat (J/(kg K); finite, greater than 0).
 * @param mu Dynamic viscosity (Pa s; finite, greater than 0).
 * @param k Thermal conductivity (W/(m K); finite, greater than 0).
 * @returns Prandtl number (dimensionless). */
export function prandtl(cp: number, mu: number, k: number): number {
  return call(() => engine().f64.prandtl(cp, mu, k));
}
/** Compute the Nusselt number.
 * @customfunction NUSSELT
 * @param h Heat transfer coefficient (W/(m² K); finite, not negative).
 * @param l Length (m; finite, greater than 0).
 * @param k Thermal conductivity (W/(m K); finite, greater than 0).
 * @returns Nusselt number (dimensionless). */
export function nusselt(h: number, l: number, k: number): number {
  return call(() => engine().f64.nusselt(h, l, k));
}
/** Compute the Biot number.
 * @customfunction BIOT
 * @param h Heat transfer coefficient (W/(m² K); finite, not negative).
 * @param l Length (m; finite, greater than 0).
 * @param k Thermal conductivity (W/(m K); finite, greater than 0).
 * @returns Biot number (dimensionless). */
export function biot(h: number, l: number, k: number): number {
  return call(() => engine().f64.biot(h, l, k));
}
/** Compute the Peclet number.
 * @customfunction PECLET
 * @param v Speed (m/s; finite, not negative).
 * @param l Length (m; finite, greater than 0).
 * @param alpha Thermal diffusivity (m²/s; finite, greater than 0).
 * @returns Peclet number (dimensionless). */
export function peclet(v: number, l: number, alpha: number): number {
  return call(() => engine().f64.peclet(v, l, alpha));
}

function badRange(reason: string): DimensionalError {
  return new DimensionalError(STATUS.BAD_CALL, "bad_call", "", reason);
}
function integer(value: number, min: number, max: number): number {
  if (!Number.isInteger(value) || value < min || value > max)
    throw badRange("integer outside range");
  return value;
}
function dimensions(vars: number[][]): { exponents: number[] }[] {
  return vars.map((row) => {
    if (row.length !== 7) throw badRange("dimension needs seven exponents");
    return { exponents: row.map((v) => integer(v, -2147483648, 2147483647)) };
  });
}
function rationals(group: number[][]): { num: number; den: number }[] {
  return group.map((row) => {
    if (row.length !== 2) throw badRange("rational needs numerator and denominator");
    return {
      num: integer(row[0] ?? NaN, -Number.MAX_SAFE_INTEGER, Number.MAX_SAFE_INTEGER),
      den: integer(row[1] ?? NaN, -Number.MAX_SAFE_INTEGER, Number.MAX_SAFE_INTEGER),
    };
  });
}
function indices(range: number[][]): number[] {
  return range.flat().map((v) => integer(v, 0, Number.MAX_SAFE_INTEGER));
}
/** Compute the stanton number.
 * @customfunction STANTON
 * @param h Heat transfer coefficient (W/(m² K)); finite, not negative.
 * @param rho Density (kg/m³); finite, greater than 0.
 * @param v Speed (m/s); finite, greater than 0.
 * @param cp Specific heat (J/(kg K)); finite, greater than 0.
 * @returns Dimensionless number. */
export function stanton(h: number, rho: number, v: number, cp: number): number {
  return call(() => engine().f64.stanton(h, rho, v, cp));
}
/** Compute the fourier number.
 * @customfunction FOURIER
 * @param alpha Thermal diffusivity (m²/s); finite, greater than 0.
 * @param t Time (s); finite, not negative.
 * @param l Length (m); finite, greater than 0.
 * @returns Dimensionless number. */
export function fourier(alpha: number, t: number, l: number): number {
  return call(() => engine().f64.fourier(alpha, t, l));
}
/** Compute the jakob number.
 * @customfunction JAKOB
 * @param cp Specific heat (J/(kg K)); finite, greater than 0.
 * @param dt Temperature difference (K); finite, any sign.
 * @param h_fg Vaporization latent heat (J/kg); finite, greater than 0.
 * @returns Dimensionless number. */
export function jakob(cp: number, dt: number, h_fg: number): number {
  return call(() => engine().f64.jakob(cp, dt, h_fg));
}
/** Compute the stefan number.
 * @customfunction STEFAN
 * @param cp Specific heat (J/(kg K)); finite, greater than 0.
 * @param dt Temperature difference (K); finite, any sign.
 * @param l_f Melting latent heat (J/kg); finite, greater than 0.
 * @returns Dimensionless number. */
export function stefan(cp: number, dt: number, l_f: number): number {
  return call(() => engine().f64.stefan(cp, dt, l_f));
}
/** Compute the graetz number.
 * @customfunction GRAETZ
 * @param v Speed (m/s); finite, not negative.
 * @param d Diameter (m); finite, greater than 0.
 * @param x Entrance distance (m); finite, greater than 0.
 * @param alpha Thermal diffusivity (m²/s); finite, greater than 0.
 * @returns Dimensionless number. */
export function graetz(v: number, d: number, x: number, alpha: number): number {
  return call(() => engine().f64.graetz(v, d, x, alpha));
}
/** Compute the boiling number.
 * @customfunction BOILING
 * @param q Heat flux (W/m²); finite, not negative.
 * @param mass_flux Mass flux (kg/(m² s)); finite, greater than 0.
 * @param h_fg Vaporization latent heat (J/kg); finite, greater than 0.
 * @returns Dimensionless number. */
export function boiling(q: number, mass_flux: number, h_fg: number): number {
  return call(() => engine().f64.boiling(q, mass_flux, h_fg));
}
/** Compute the schmidt number.
 * @customfunction SCHMIDT
 * @param nu Kinematic viscosity (m²/s); finite, greater than 0.
 * @param d Diffusivity (m²/s); finite, greater than 0.
 * @returns Dimensionless number. */
export function schmidt(nu: number, d: number): number {
  return call(() => engine().f64.schmidt(nu, d));
}
/** Compute the sherwood number.
 * @customfunction SHERWOOD
 * @param hm Mass transfer coefficient (m/s); finite, not negative.
 * @param l Length (m); finite, greater than 0.
 * @param d Diffusivity (m²/s); finite, greater than 0.
 * @returns Dimensionless number. */
export function sherwood(hm: number, l: number, d: number): number {
  return call(() => engine().f64.sherwood(hm, l, d));
}
/** Compute the lewis number.
 * @customfunction LEWIS
 * @param alpha Thermal diffusivity (m²/s); finite, greater than 0.
 * @param d Diffusivity (m²/s); finite, greater than 0.
 * @returns Dimensionless number. */
export function lewis(alpha: number, d: number): number {
  return call(() => engine().f64.lewis(alpha, d));
}
/** Compute the mass peclet number.
 * @customfunction MASS_PECLET
 * @param v Speed (m/s); finite, not negative.
 * @param l Length (m); finite, greater than 0.
 * @param d Diffusivity (m²/s); finite, greater than 0.
 * @returns Dimensionless number. */
export function mass_peclet(v: number, l: number, d: number): number {
  return call(() => engine().f64.massPeclet(v, l, d));
}
/** Compute the damkohler number.
 * @customfunction DAMKOHLER
 * @param k Reaction rate (s⁻¹); finite, not negative.
 * @param l Length (m); finite, greater than 0.
 * @param v Speed (m/s); finite, greater than 0.
 * @returns Dimensionless number. */
export function damkohler(k: number, l: number, v: number): number {
  return call(() => engine().f64.damkohler(k, l, v));
}
/** Compute the thiele modulus number.
 * @customfunction THIELE_MODULUS
 * @param l Length (m); finite, not negative.
 * @param k Reaction rate (s⁻¹); finite, not negative.
 * @param d Diffusivity (m²/s); finite, greater than 0.
 * @returns Dimensionless number. */
export function thiele_modulus(l: number, k: number, d: number): number {
  return call(() => engine().f64.thieleModulus(l, k, d));
}
/** Compute the mass stanton number.
 * @customfunction MASS_STANTON
 * @param hm Mass transfer coefficient (m/s); finite, not negative.
 * @param v Speed (m/s); finite, greater than 0.
 * @returns Dimensionless number. */
export function mass_stanton(hm: number, v: number): number {
  return call(() => engine().f64.massStanton(hm, v));
}
/** Compute the mass biot number.
 * @customfunction MASS_BIOT
 * @param hm Mass transfer coefficient (m/s); finite, not negative.
 * @param l Length (m); finite, greater than 0.
 * @param d Diffusivity (m²/s); finite, greater than 0.
 * @returns Dimensionless number. */
export function mass_biot(hm: number, l: number, d: number): number {
  return call(() => engine().f64.massBiot(hm, l, d));
}
/** Rank.
 * @customfunction RANK
 * @param vars 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).
 * @returns Dimensionless rank. */
export function rank(vars: number[][]): number {
  return call(() => engine().f64.rank(dimensions(vars)));
}
/** Product dimension.
 * @customfunction PRODUCT_DIMENSION
 * @param vars 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).
 * @param exponents Integer powers (unitless; safe integers), one per variable, row by row.
 * @returns One row: M, L, T, I, Θ, N, J integer exponents (unitless). */
export function product_dimension(vars: number[][], exponents: number[][]): number[][] {
  return call(() => [
    Array.from(
      engine().f64.productDimension(
        dimensions(vars),
        exponents.flat().map((v) => integer(v, -Number.MAX_SAFE_INTEGER, Number.MAX_SAFE_INTEGER)),
      ).exponents,
    ),
  ]);
}
/** Format dimension.
 * @customfunction FORMAT_DIMENSION
 * @param d One row of seven i32 exponents, M, L, T, I, Θ, N, J (unitless).
 * @param buf UTF-8 byte capacity (unitless nonnegative integer); must fit text.
 * @returns Dimension text (unitless). */
export function format_dimension(d: number[][], buf: number): string {
  return call(() =>
    engine().f64.formatDimension(
      dimensions(d)[0] ?? { exponents: [] },
      integer(buf, 0, Number.MAX_SAFE_INTEGER),
    ),
  );
}
/** Parse dimension.
 * @customfunction PARSE_DIMENSION
 * @param text Dimension grammar M L T I Θ N J, alias Theta, signed i32 powers (unitless).
 * @returns One row: M, L, T, I, Θ, N, J integer exponents (unitless). */
export function parse_dimension(text: string): number[][] {
  return call(() => [Array.from(engine().f64.parseDimension(text).exponents)]);
}
/** Nullspace basis.
 * @customfunction NULLSPACE_BASIS
 * @param vars 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).
 * @returns Integer exponent vectors, one per row in variable order (unitless). */
export function nullspace_basis(vars: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.nullspaceBasis(dimensions(vars))
      .map((row) => Array.from(row)),
  );
}
/** Default repeating.
 * @customfunction DEFAULT_REPEATING
 * @param vars 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).
 * @returns Column of zero-based repeating indices (unitless). */
export function default_repeating(vars: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.defaultRepeating(dimensions(vars))
      .map((v) => [v]),
  );
}
/** Repeating by preference.
 * @customfunction REPEATING_BY_PREFERENCE
 * @param vars 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).
 * @param order Permutation of zero-based variable indices (unitless integers), row by row.
 * @returns Column of zero-based repeating indices (unitless). */
export function repeating_by_preference(vars: number[][], order: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.repeatingByPreference(dimensions(vars), indices(order))
      .map((v) => [v]),
  );
}
/** Is repeating set.
 * @customfunction IS_REPEATING_SET
 * @param vars 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).
 * @param repeating Distinct zero-based indices below variable count (unitless integers), row by row.
 * @returns TRUE for an independent set of rank size (unitless). */
export function is_repeating_set(vars: number[][], repeating: number[][]): boolean {
  return call(() => engine().f64.isRepeatingSet(dimensions(vars), indices(repeating)));
}
/** Pi groups.
 * @customfunction PI_GROUPS
 * @param vars 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).
 * @param repeating Independent rank-size set of distinct zero-based variable indices (unitless integers).
 * @returns One row per group: numerator, denominator pairs in variable order (unitless). */
export function pi_groups(vars: number[][], repeating: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.piGroups(dimensions(vars), indices(repeating))
      .map((row) => row.flatMap((r) => [Number(r.num), Number(r.den)])),
  );
}
/** Pi value.
 * @customfunction PI_VALUE
 * @param group 1–16 numerator, denominator pairs; half-integers within ±16 (unitless).
 * @param values Positive finite coherent values in group order, row by row.
 * @returns Dimensionless group value. */
export function pi_value(group: number[][], values: number[][]): number {
  return call(() => engine().f64.piValue(rationals(group), values.flat()));
}
/** Prototype value.
 * @customfunction PROTOTYPE_VALUE
 * @param group 1–16 numerator, denominator pairs; half-integers within ±16 (unitless).
 * @param model Positive finite coherent model values in group order, row by row.
 * @param prototype Positive finite prototype values in group order, row by row.
 * @param unknown Zero-based integer index of exponent 1 or -1 (unitless).
 * @returns Prototype value in the coherent unit of the unknown. */
export function prototype_value(
  group: number[][],
  model: number[][],
  prototype: number[][],
  unknown: number,
): number {
  return call(() =>
    engine().f64.prototypeValue(
      rationals(group),
      model.flat(),
      prototype.flat(),
      integer(unknown, 0, Number.MAX_SAFE_INTEGER),
    ),
  );
}

function oneDimension(range: number[][]): { exponents: number[] } {
  if (range.length !== 1) throw badRange("dimension needs one row");
  return dimensions(range)[0] ?? { exponents: [] };
}
function rationalParts(range: number[][]): number[] {
  if (range.length !== 1) throw badRange("rational needs one row");
  const value = rationals(range)[0];
  if (!value) throw badRange("rational needs numerator and denominator");
  return [value.num, value.den];
}
/** Multiply two dimensions.
 * @customfunction DIMENSION_PRODUCT
 * @param a One row of seven i32 exponents M, L, T, I, Θ, N, J (unitless).
 * @param b One row of seven i32 exponents M, L, T, I, Θ, N, J (unitless).
 * @returns One row of seven checked i32 exponents (unitless). */
export function dimension_product(a: number[][], b: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.dimensionProduct(oneDimension(a), oneDimension(b)).exponents)]);
}
/** Divide two dimensions.
 * @customfunction DIMENSION_QUOTIENT
 * @param a One row of seven i32 exponents M, L, T, I, Θ, N, J (unitless).
 * @param b One row of seven i32 exponents M, L, T, I, Θ, N, J (unitless).
 * @returns One row of seven checked i32 exponents (unitless). */
export function dimension_quotient(a: number[][], b: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.dimensionQuotient(oneDimension(a), oneDimension(b)).exponents)]);
}
/** Raise a dimension to an integer power.
 * @customfunction DIMENSION_POWER
 * @param d One row of seven i32 exponents M, L, T, I, Θ, N, J (unitless).
 * @param exponent Integer power in the i32 range (unitless).
 * @returns One row of seven checked i32 exponents (unitless). */
export function dimension_power(d: number[][], exponent: number): number[][] {
  return call(() => [Array.from(engine().f64.dimensionPower(oneDimension(d), integer(exponent, -2147483648, 2147483647)).exponents)]);
}
/** Compute the reduced row echelon form with pivot information.
 * @customfunction ECHELON_FORM
 * @param vars 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).
 * @returns One row of the wasm echelon data (unitless): rank, width, pivots, then numerator/denominator pairs. */
export function echelon_form(vars: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.call("echelon_form", dimensions(vars).flatMap((d) => d.exponents)))]);
}
/** Construct a reduced rational number.
 * @customfunction RATIONAL_NEW
 * @param num Numerator (unitless safe integer).
 * @param den Nonzero denominator (unitless safe integer).
 * @returns One row: reduced numerator and positive denominator (unitless). */
export function rational_new(num: number, den: number): number[][] {
  return call(() => [Array.from(engine().f64.call("rational_new", rationalParts([[num, den]])))]);
}
/** Add two rational numbers.
 * @customfunction RATIONAL_CHECKED_ADD
 * @param a One row: numerator, denominator (unitless safe integers; denominator nonzero).
 * @param b One row: numerator, denominator (unitless safe integers; denominator nonzero).
 * @returns One row: reduced numerator and positive denominator (unitless). */
export function rational_checked_add(a: number[][], b: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.call("rational_checked_add", [...rationalParts(a), ...rationalParts(b)]))]);
}
/** Subtract two rational numbers.
 * @customfunction RATIONAL_CHECKED_SUB
 * @param a One row: numerator, denominator (unitless safe integers; denominator nonzero).
 * @param b One row: numerator, denominator (unitless safe integers; denominator nonzero).
 * @returns One row: reduced numerator and positive denominator (unitless). */
export function rational_checked_sub(a: number[][], b: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.call("rational_checked_sub", [...rationalParts(a), ...rationalParts(b)]))]);
}
/** Multiply two rational numbers.
 * @customfunction RATIONAL_CHECKED_MUL
 * @param a One row: numerator, denominator (unitless safe integers; denominator nonzero).
 * @param b One row: numerator, denominator (unitless safe integers; denominator nonzero).
 * @returns One row: reduced numerator and positive denominator (unitless). */
export function rational_checked_mul(a: number[][], b: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.call("rational_checked_mul", [...rationalParts(a), ...rationalParts(b)]))]);
}
/** Divide two rational numbers.
 * @customfunction RATIONAL_CHECKED_DIV
 * @param a One row: numerator, denominator (unitless safe integers; denominator nonzero).
 * @param b One row: nonzero numerator, denominator (unitless safe integers; denominator nonzero).
 * @returns One row: reduced numerator and positive denominator (unitless). */
export function rational_checked_div(a: number[][], b: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.call("rational_checked_div", [...rationalParts(a), ...rationalParts(b)]))]);
}
/** Negate a rational number.
 * @customfunction RATIONAL_CHECKED_NEG
 * @param a One row: numerator, denominator (unitless safe integers; denominator nonzero).
 * @returns One row: reduced numerator and positive denominator (unitless). */
export function rational_checked_neg(a: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.call("rational_checked_neg", rationalParts(a)))]);
}
