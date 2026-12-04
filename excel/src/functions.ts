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
