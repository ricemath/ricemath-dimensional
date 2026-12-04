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
