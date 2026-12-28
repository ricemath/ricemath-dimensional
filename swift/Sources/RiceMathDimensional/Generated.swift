// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.

import CRiceMathDimensional

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.
public func reynolds(rho: Double, v: Double, l: Double, mu: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_reynolds(rho, v, l, mu, &out, &detail), detail)
    return out
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.
public func reynolds(rho: Float, v: Float, l: Float, mu: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_reynolds_f32(rho, v, l, mu, &out, &detail), detail)
    return out
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.
public func reynoldsKinematic(v: Double, l: Double, nu: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_reynolds_kinematic(v, l, nu, &out, &detail), detail)
    return out
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.
public func reynoldsKinematic(v: Float, l: Float, nu: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_reynolds_kinematic_f32(v, l, nu, &out, &detail), detail)
    return out
}

/// Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
public func mach(v: Double, c: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_mach(v, c, &out, &detail), detail)
    return out
}

/// Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
public func mach(v: Float, c: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_mach_f32(v, c, &out, &detail), detail)
    return out
}

/// Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.
public func froude(v: Double, g: Double, l: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_froude(v, g, l, &out, &detail), detail)
    return out
}

/// Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.
public func froude(v: Float, g: Float, l: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_froude_f32(v, g, l, &out, &detail), detail)
    return out
}

/// Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.
public func euler(dp: Double, rho: Double, v: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_euler(dp, rho, v, &out, &detail), detail)
    return out
}

/// Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.
public func euler(dp: Float, rho: Float, v: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_euler_f32(dp, rho, v, &out, &detail), detail)
    return out
}

/// Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.
public func strouhal(f: Double, l: Double, v: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_strouhal(f, l, v, &out, &detail), detail)
    return out
}

/// Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.
public func strouhal(f: Float, l: Float, v: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_strouhal_f32(f, l, v, &out, &detail), detail)
    return out
}

/// Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
public func knudsen(lambda: Double, l: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_knudsen(lambda, l, &out, &detail), detail)
    return out
}

/// Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
public func knudsen(lambda: Float, l: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_knudsen_f32(lambda, l, &out, &detail), detail)
    return out
}

/// Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.
public func weber(rho: Double, v: Double, l: Double, sigma: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_weber(rho, v, l, sigma, &out, &detail), detail)
    return out
}

/// Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.
public func weber(rho: Float, v: Float, l: Float, sigma: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_weber_f32(rho, v, l, sigma, &out, &detail), detail)
    return out
}

/// Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.
public func capillary(mu: Double, v: Double, sigma: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_capillary(mu, v, sigma, &out, &detail), detail)
    return out
}

/// Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.
public func capillary(mu: Float, v: Float, sigma: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_capillary_f32(mu, v, sigma, &out, &detail), detail)
    return out
}

/// Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.
public func bond(drho: Double, g: Double, l: Double, sigma: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_bond(drho, g, l, sigma, &out, &detail), detail)
    return out
}

/// Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.
public func bond(drho: Float, g: Float, l: Float, sigma: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_bond_f32(drho, g, l, sigma, &out, &detail), detail)
    return out
}

/// Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.
public func prandtl(cp: Double, mu: Double, k: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_prandtl(cp, mu, k, &out, &detail), detail)
    return out
}

/// Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.
public func prandtl(cp: Float, mu: Float, k: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_prandtl_f32(cp, mu, k, &out, &detail), detail)
    return out
}

/// Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.
public func nusselt(h: Double, l: Double, k: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_nusselt(h, l, k, &out, &detail), detail)
    return out
}

/// Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.
public func nusselt(h: Float, l: Float, k: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_nusselt_f32(h, l, k, &out, &detail), detail)
    return out
}

/// Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.
public func biot(h: Double, l: Double, k: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_biot(h, l, k, &out, &detail), detail)
    return out
}

/// Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.
public func biot(h: Float, l: Float, k: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_biot_f32(h, l, k, &out, &detail), detail)
    return out
}

/// Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.
public func peclet(v: Double, l: Double, alpha: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_peclet(v, l, alpha, &out, &detail), detail)
    return out
}

/// Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.
public func peclet(v: Float, l: Float, alpha: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_peclet_f32(v, l, alpha, &out, &detail), detail)
    return out
}

/// Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.
public func stanton(h: Double, rho: Double, v: Double, cp: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_stanton(h, rho, v, cp, &out, &detail), detail)
    return out
}

/// Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.
public func stanton(h: Float, rho: Float, v: Float, cp: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_stanton_f32(h, rho, v, cp, &out, &detail), detail)
    return out
}

/// Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.
public func fourier(alpha: Double, t: Double, l: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_fourier(alpha, t, l, &out, &detail), detail)
    return out
}

/// Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.
public func fourier(alpha: Float, t: Float, l: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_fourier_f32(alpha, t, l, &out, &detail), detail)
    return out
}

/// Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.
public func schmidt(nu: Double, d: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_schmidt(nu, d, &out, &detail), detail)
    return out
}

/// Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.
public func schmidt(nu: Float, d: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_schmidt_f32(nu, d, &out, &detail), detail)
    return out
}

/// Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.
public func sherwood(hm: Double, l: Double, d: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_sherwood(hm, l, d, &out, &detail), detail)
    return out
}

/// Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.
public func sherwood(hm: Float, l: Float, d: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_sherwood_f32(hm, l, d, &out, &detail), detail)
    return out
}

/// Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.
public func lewis(alpha: Double, d: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_lewis(alpha, d, &out, &detail), detail)
    return out
}

/// Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.
public func lewis(alpha: Float, d: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_lewis_f32(alpha, d, &out, &detail), detail)
    return out
}

/// Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.
public func massPeclet(v: Double, l: Double, d: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_mass_peclet(v, l, d, &out, &detail), detail)
    return out
}

/// Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.
public func massPeclet(v: Float, l: Float, d: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_mass_peclet_f32(v, l, d, &out, &detail), detail)
    return out
}

/// Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.
public func grashof(g: Double, beta: Double, dt: Double, l: Double, nu: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_grashof(g, beta, dt, l, nu, &out, &detail), detail)
    return out
}

/// Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.
public func grashof(g: Float, beta: Float, dt: Float, l: Float, nu: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_grashof_f32(g, beta, dt, l, nu, &out, &detail), detail)
    return out
}

/// Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.
public func rayleigh(g: Double, beta: Double, dt: Double, l: Double, nu: Double, alpha: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_rayleigh(g, beta, dt, l, nu, alpha, &out, &detail), detail)
    return out
}

/// Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.
public func rayleigh(g: Float, beta: Float, dt: Float, l: Float, nu: Float, alpha: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_rayleigh_f32(g, beta, dt, l, nu, alpha, &out, &detail), detail)
    return out
}

/// Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.
public func richardson(g: Double, beta: Double, dt: Double, l: Double, v: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_richardson(g, beta, dt, l, v, &out, &detail), detail)
    return out
}

/// Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.
public func richardson(g: Float, beta: Float, dt: Float, l: Float, v: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_richardson_f32(g, beta, dt, l, v, &out, &detail), detail)
    return out
}

/// Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.
public func eckert(v: Double, cp: Double, dt: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_eckert(v, cp, dt, &out, &detail), detail)
    return out
}

/// Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.
public func eckert(v: Float, cp: Float, dt: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_eckert_f32(v, cp, dt, &out, &detail), detail)
    return out
}

/// Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.
public func archimedes(rho: Double, drho: Double, g: Double, l: Double, mu: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_archimedes(rho, drho, g, l, mu, &out, &detail), detail)
    return out
}

/// Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.
public func archimedes(rho: Float, drho: Float, g: Float, l: Float, mu: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_archimedes_f32(rho, drho, g, l, mu, &out, &detail), detail)
    return out
}

/// Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.
public func galilei(g: Double, l: Double, nu: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_galilei(g, l, nu, &out, &detail), detail)
    return out
}

/// Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.
public func galilei(g: Float, l: Float, nu: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_galilei_f32(g, l, nu, &out, &detail), detail)
    return out
}

/// Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.
public func morton(g: Double, mu: Double, drho: Double, rho: Double, sigma: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_morton(g, mu, drho, rho, sigma, &out, &detail), detail)
    return out
}

/// Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.
public func morton(g: Float, mu: Float, drho: Float, rho: Float, sigma: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_morton_f32(g, mu, drho, rho, sigma, &out, &detail), detail)
    return out
}

/// Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.
public func ohnesorge(mu: Double, rho: Double, sigma: Double, l: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_ohnesorge(mu, rho, sigma, l, &out, &detail), detail)
    return out
}

/// Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.
public func ohnesorge(mu: Float, rho: Float, sigma: Float, l: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_ohnesorge_f32(mu, rho, sigma, l, &out, &detail), detail)
    return out
}

/// Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.
public func dean(rho: Double, v: Double, d: Double, mu: Double, dc: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_dean(rho, v, d, mu, dc, &out, &detail), detail)
    return out
}

/// Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.
public func dean(rho: Float, v: Float, d: Float, mu: Float, dc: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_dean_f32(rho, v, d, mu, dc, &out, &detail), detail)
    return out
}

/// Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.
public func rossby(v: Double, f: Double, l: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_rossby(v, f, l, &out, &detail), detail)
    return out
}

/// Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.
public func rossby(v: Float, f: Float, l: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_rossby_f32(v, f, l, &out, &detail), detail)
    return out
}

/// Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.
public func ekman(nu: Double, f: Double, l: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_ekman(nu, f, l, &out, &detail), detail)
    return out
}

/// Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.
public func ekman(nu: Float, f: Float, l: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_ekman_f32(nu, f, l, &out, &detail), detail)
    return out
}

/// Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.
public func cauchy(rho: Double, v: Double, kBulk: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_cauchy(rho, v, kBulk, &out, &detail), detail)
    return out
}

/// Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.
public func cauchy(rho: Float, v: Float, kBulk: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_cauchy_f32(rho, v, kBulk, &out, &detail), detail)
    return out
}

/// Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.
public func stokesNumber(tau: Double, v: Double, l: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_stokes_number(tau, v, l, &out, &detail), detail)
    return out
}

/// Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.
public func stokesNumber(tau: Float, v: Float, l: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_stokes_number_f32(tau, v, l, &out, &detail), detail)
    return out
}

/// Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.
public func hartmann(b: Double, l: Double, sigmaE: Double, mu: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_hartmann(b, l, sigmaE, mu, &out, &detail), detail)
    return out
}

/// Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.
public func hartmann(b: Float, l: Float, sigmaE: Float, mu: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_hartmann_f32(b, l, sigmaE, mu, &out, &detail), detail)
    return out
}

/// Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.
public func jakob(cp: Double, dt: Double, hFg: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_jakob(cp, dt, hFg, &out, &detail), detail)
    return out
}

/// Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.
public func jakob(cp: Float, dt: Float, hFg: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_jakob_f32(cp, dt, hFg, &out, &detail), detail)
    return out
}

/// Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.
public func stefan(cp: Double, dt: Double, lF: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_stefan(cp, dt, lF, &out, &detail), detail)
    return out
}

/// Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.
public func stefan(cp: Float, dt: Float, lF: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_stefan_f32(cp, dt, lF, &out, &detail), detail)
    return out
}

/// Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.
public func graetz(v: Double, d: Double, x: Double, alpha: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_graetz(v, d, x, alpha, &out, &detail), detail)
    return out
}

/// Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.
public func graetz(v: Float, d: Float, x: Float, alpha: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_graetz_f32(v, d, x, alpha, &out, &detail), detail)
    return out
}

/// Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.
public func boiling(q: Double, massFlux: Double, hFg: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_boiling(q, massFlux, hFg, &out, &detail), detail)
    return out
}

/// Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.
public func boiling(q: Float, massFlux: Float, hFg: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_boiling_f32(q, massFlux, hFg, &out, &detail), detail)
    return out
}

/// Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.
public func damkohler(k: Double, l: Double, v: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_damkohler(k, l, v, &out, &detail), detail)
    return out
}

/// Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.
public func damkohler(k: Float, l: Float, v: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_damkohler_f32(k, l, v, &out, &detail), detail)
    return out
}

/// Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.
public func thieleModulus(l: Double, k: Double, d: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_thiele_modulus(l, k, d, &out, &detail), detail)
    return out
}

/// Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.
public func thieleModulus(l: Float, k: Float, d: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_thiele_modulus_f32(l, k, d, &out, &detail), detail)
    return out
}

/// Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.
public func massStanton(hm: Double, v: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_mass_stanton(hm, v, &out, &detail), detail)
    return out
}

/// Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.
public func massStanton(hm: Float, v: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_mass_stanton_f32(hm, v, &out, &detail), detail)
    return out
}

/// Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.
public func massBiot(hm: Double, l: Double, d: Double) throws -> Double {
    var out: Double = 0.0
    var detail = Detail()
    try check(rm_dimensional_mass_biot(hm, l, d, &out, &detail), detail)
    return out
}

/// Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.
public func massBiot(hm: Float, l: Float, d: Float) throws -> Float {
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_mass_biot_f32(hm, l, d, &out, &detail), detail)
    return out
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.
public func reynoldsPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 4, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_reynolds_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.
public func reynoldsKinematicPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_reynolds_kinematic_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
public func machPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 2, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_mach_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.
public func froudePropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_froude_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.
public func eulerPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_euler_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.
public func strouhalPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_strouhal_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
public func knudsenPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 2, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_knudsen_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.
public func weberPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 4, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_weber_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.
public func capillaryPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_capillary_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.
public func bondPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 4, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_bond_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.
public func prandtlPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_prandtl_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.
public func nusseltPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_nusselt_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.
public func biotPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_biot_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.
public func pecletPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_peclet_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.
public func stantonPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 4, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_stanton_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.
public func fourierPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_fourier_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.
public func schmidtPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 2, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_schmidt_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.
public func sherwoodPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_sherwood_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.
public func lewisPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 2, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_lewis_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.
public func massPecletPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_mass_peclet_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.
public func grashofPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 5, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_grashof_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.
public func rayleighPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 6, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_rayleigh_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.
public func richardsonPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 5, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_richardson_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.
public func eckertPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_eckert_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.
public func archimedesPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 5, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_archimedes_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.
public func galileiPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_galilei_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.
public func mortonPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 5, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_morton_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.
public func ohnesorgePropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 4, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_ohnesorge_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.
public func deanPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 5, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_dean_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.
public func rossbyPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_rossby_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.
public func ekmanPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_ekman_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.
public func cauchyPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_cauchy_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.
public func stokesNumberPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_stokes_number_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.
public func hartmannPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 4, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_hartmann_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.
public func jakobPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_jakob_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.
public func stefanPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_stefan_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.
public func graetzPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 4, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_graetz_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.
public func boilingPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_boiling_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.
public func damkohlerPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_damkohler_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.
public func thieleModulusPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_thiele_modulus_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.
public func massStantonPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 2, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_mass_stanton_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.
public func massBiotPropagate(
    values: [Double], stdDevs: [Double], correlation: [Double]? = nil
) throws -> PropagationResult {
    try propagateCall(inputs: 3, values: values, stdDevs: stdDevs,
        correlation: correlation) { v, s, c, ov, os, on, og, d in
        rm_dimensional_mass_biot_propagate(v, s, c, ov, os, on, og, d)
    }
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.
public func reynolds(rho: Measured, v: Measured, l: Measured, mu: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_reynolds_u(rho.c, v.c, l.c, mu.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.
public func reynolds(rho: MeasuredFloat, v: MeasuredFloat, l: MeasuredFloat, mu: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_reynolds_f32_u(rho.c, v.c, l.c, mu.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.
public func reynoldsKinematic(v: Measured, l: Measured, nu: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_reynolds_kinematic_u(v.c, l.c, nu.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.
public func reynoldsKinematic(v: MeasuredFloat, l: MeasuredFloat, nu: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_reynolds_kinematic_f32_u(v.c, l.c, nu.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
public func mach(v: Measured, c: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_mach_u(v.c, c.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
public func mach(v: MeasuredFloat, c: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_mach_f32_u(v.c, c.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.
public func froude(v: Measured, g: Measured, l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_froude_u(v.c, g.c, l.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.
public func froude(v: MeasuredFloat, g: MeasuredFloat, l: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_froude_f32_u(v.c, g.c, l.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.
public func euler(dp: Measured, rho: Measured, v: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_euler_u(dp.c, rho.c, v.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.
public func euler(dp: MeasuredFloat, rho: MeasuredFloat, v: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_euler_f32_u(dp.c, rho.c, v.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.
public func strouhal(f: Measured, l: Measured, v: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_strouhal_u(f.c, l.c, v.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.
public func strouhal(f: MeasuredFloat, l: MeasuredFloat, v: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_strouhal_f32_u(f.c, l.c, v.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
public func knudsen(lambda: Measured, l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_knudsen_u(lambda.c, l.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
public func knudsen(lambda: MeasuredFloat, l: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_knudsen_f32_u(lambda.c, l.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.
public func weber(rho: Measured, v: Measured, l: Measured, sigma: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_weber_u(rho.c, v.c, l.c, sigma.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.
public func weber(rho: MeasuredFloat, v: MeasuredFloat, l: MeasuredFloat, sigma: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_weber_f32_u(rho.c, v.c, l.c, sigma.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.
public func capillary(mu: Measured, v: Measured, sigma: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_capillary_u(mu.c, v.c, sigma.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.
public func capillary(mu: MeasuredFloat, v: MeasuredFloat, sigma: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_capillary_f32_u(mu.c, v.c, sigma.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.
public func bond(drho: Measured, g: Measured, l: Measured, sigma: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_bond_u(drho.c, g.c, l.c, sigma.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.
public func bond(drho: MeasuredFloat, g: MeasuredFloat, l: MeasuredFloat, sigma: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_bond_f32_u(drho.c, g.c, l.c, sigma.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.
public func prandtl(cp: Measured, mu: Measured, k: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_prandtl_u(cp.c, mu.c, k.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.
public func prandtl(cp: MeasuredFloat, mu: MeasuredFloat, k: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_prandtl_f32_u(cp.c, mu.c, k.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.
public func nusselt(h: Measured, l: Measured, k: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_nusselt_u(h.c, l.c, k.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.
public func nusselt(h: MeasuredFloat, l: MeasuredFloat, k: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_nusselt_f32_u(h.c, l.c, k.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.
public func biot(h: Measured, l: Measured, k: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_biot_u(h.c, l.c, k.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.
public func biot(h: MeasuredFloat, l: MeasuredFloat, k: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_biot_f32_u(h.c, l.c, k.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.
public func peclet(v: Measured, l: Measured, alpha: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_peclet_u(v.c, l.c, alpha.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.
public func peclet(v: MeasuredFloat, l: MeasuredFloat, alpha: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_peclet_f32_u(v.c, l.c, alpha.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.
public func stanton(h: Measured, rho: Measured, v: Measured, cp: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_stanton_u(h.c, rho.c, v.c, cp.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.
public func stanton(h: MeasuredFloat, rho: MeasuredFloat, v: MeasuredFloat, cp: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_stanton_f32_u(h.c, rho.c, v.c, cp.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.
public func fourier(alpha: Measured, t: Measured, l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_fourier_u(alpha.c, t.c, l.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.
public func fourier(alpha: MeasuredFloat, t: MeasuredFloat, l: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_fourier_f32_u(alpha.c, t.c, l.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.
public func schmidt(nu: Measured, d: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_schmidt_u(nu.c, d.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.
public func schmidt(nu: MeasuredFloat, d: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_schmidt_f32_u(nu.c, d.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.
public func sherwood(hm: Measured, l: Measured, d: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_sherwood_u(hm.c, l.c, d.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.
public func sherwood(hm: MeasuredFloat, l: MeasuredFloat, d: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_sherwood_f32_u(hm.c, l.c, d.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.
public func lewis(alpha: Measured, d: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_lewis_u(alpha.c, d.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.
public func lewis(alpha: MeasuredFloat, d: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_lewis_f32_u(alpha.c, d.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.
public func massPeclet(v: Measured, l: Measured, d: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_mass_peclet_u(v.c, l.c, d.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.
public func massPeclet(v: MeasuredFloat, l: MeasuredFloat, d: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_mass_peclet_f32_u(v.c, l.c, d.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.
public func grashof(g: Measured, beta: Measured, dt: Measured, l: Measured, nu: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_grashof_u(g.c, beta.c, dt.c, l.c, nu.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.
public func grashof(g: MeasuredFloat, beta: MeasuredFloat, dt: MeasuredFloat, l: MeasuredFloat, nu: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_grashof_f32_u(g.c, beta.c, dt.c, l.c, nu.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.
public func rayleigh(g: Measured, beta: Measured, dt: Measured, l: Measured, nu: Measured, alpha: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_rayleigh_u(g.c, beta.c, dt.c, l.c, nu.c, alpha.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.
public func rayleigh(g: MeasuredFloat, beta: MeasuredFloat, dt: MeasuredFloat, l: MeasuredFloat, nu: MeasuredFloat, alpha: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_rayleigh_f32_u(g.c, beta.c, dt.c, l.c, nu.c, alpha.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.
public func richardson(g: Measured, beta: Measured, dt: Measured, l: Measured, v: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_richardson_u(g.c, beta.c, dt.c, l.c, v.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.
public func richardson(g: MeasuredFloat, beta: MeasuredFloat, dt: MeasuredFloat, l: MeasuredFloat, v: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_richardson_f32_u(g.c, beta.c, dt.c, l.c, v.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.
public func eckert(v: Measured, cp: Measured, dt: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_eckert_u(v.c, cp.c, dt.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.
public func eckert(v: MeasuredFloat, cp: MeasuredFloat, dt: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_eckert_f32_u(v.c, cp.c, dt.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.
public func archimedes(rho: Measured, drho: Measured, g: Measured, l: Measured, mu: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_archimedes_u(rho.c, drho.c, g.c, l.c, mu.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.
public func archimedes(rho: MeasuredFloat, drho: MeasuredFloat, g: MeasuredFloat, l: MeasuredFloat, mu: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_archimedes_f32_u(rho.c, drho.c, g.c, l.c, mu.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.
public func galilei(g: Measured, l: Measured, nu: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_galilei_u(g.c, l.c, nu.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.
public func galilei(g: MeasuredFloat, l: MeasuredFloat, nu: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_galilei_f32_u(g.c, l.c, nu.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.
public func morton(g: Measured, mu: Measured, drho: Measured, rho: Measured, sigma: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_morton_u(g.c, mu.c, drho.c, rho.c, sigma.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.
public func morton(g: MeasuredFloat, mu: MeasuredFloat, drho: MeasuredFloat, rho: MeasuredFloat, sigma: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_morton_f32_u(g.c, mu.c, drho.c, rho.c, sigma.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.
public func ohnesorge(mu: Measured, rho: Measured, sigma: Measured, l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_ohnesorge_u(mu.c, rho.c, sigma.c, l.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.
public func ohnesorge(mu: MeasuredFloat, rho: MeasuredFloat, sigma: MeasuredFloat, l: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_ohnesorge_f32_u(mu.c, rho.c, sigma.c, l.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.
public func dean(rho: Measured, v: Measured, d: Measured, mu: Measured, dc: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_dean_u(rho.c, v.c, d.c, mu.c, dc.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.
public func dean(rho: MeasuredFloat, v: MeasuredFloat, d: MeasuredFloat, mu: MeasuredFloat, dc: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_dean_f32_u(rho.c, v.c, d.c, mu.c, dc.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.
public func rossby(v: Measured, f: Measured, l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_rossby_u(v.c, f.c, l.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.
public func rossby(v: MeasuredFloat, f: MeasuredFloat, l: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_rossby_f32_u(v.c, f.c, l.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.
public func ekman(nu: Measured, f: Measured, l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_ekman_u(nu.c, f.c, l.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.
public func ekman(nu: MeasuredFloat, f: MeasuredFloat, l: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_ekman_f32_u(nu.c, f.c, l.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.
public func cauchy(rho: Measured, v: Measured, kBulk: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_cauchy_u(rho.c, v.c, kBulk.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.
public func cauchy(rho: MeasuredFloat, v: MeasuredFloat, kBulk: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_cauchy_f32_u(rho.c, v.c, kBulk.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.
public func stokesNumber(tau: Measured, v: Measured, l: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_stokes_number_u(tau.c, v.c, l.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.
public func stokesNumber(tau: MeasuredFloat, v: MeasuredFloat, l: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_stokes_number_f32_u(tau.c, v.c, l.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.
public func hartmann(b: Measured, l: Measured, sigmaE: Measured, mu: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_hartmann_u(b.c, l.c, sigmaE.c, mu.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.
public func hartmann(b: MeasuredFloat, l: MeasuredFloat, sigmaE: MeasuredFloat, mu: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_hartmann_f32_u(b.c, l.c, sigmaE.c, mu.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.
public func jakob(cp: Measured, dt: Measured, hFg: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_jakob_u(cp.c, dt.c, hFg.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.
public func jakob(cp: MeasuredFloat, dt: MeasuredFloat, hFg: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_jakob_f32_u(cp.c, dt.c, hFg.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.
public func stefan(cp: Measured, dt: Measured, lF: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_stefan_u(cp.c, dt.c, lF.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.
public func stefan(cp: MeasuredFloat, dt: MeasuredFloat, lF: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_stefan_f32_u(cp.c, dt.c, lF.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.
public func graetz(v: Measured, d: Measured, x: Measured, alpha: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_graetz_u(v.c, d.c, x.c, alpha.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.
public func graetz(v: MeasuredFloat, d: MeasuredFloat, x: MeasuredFloat, alpha: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_graetz_f32_u(v.c, d.c, x.c, alpha.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.
public func boiling(q: Measured, massFlux: Measured, hFg: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_boiling_u(q.c, massFlux.c, hFg.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.
public func boiling(q: MeasuredFloat, massFlux: MeasuredFloat, hFg: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_boiling_f32_u(q.c, massFlux.c, hFg.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.
public func damkohler(k: Measured, l: Measured, v: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_damkohler_u(k.c, l.c, v.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.
public func damkohler(k: MeasuredFloat, l: MeasuredFloat, v: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_damkohler_f32_u(k.c, l.c, v.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.
public func thieleModulus(l: Measured, k: Measured, d: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_thiele_modulus_u(l.c, k.c, d.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.
public func thieleModulus(l: MeasuredFloat, k: MeasuredFloat, d: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_thiele_modulus_f32_u(l.c, k.c, d.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.
public func massStanton(hm: Measured, v: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_mass_stanton_u(hm.c, v.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.
public func massStanton(hm: MeasuredFloat, v: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_mass_stanton_f32_u(hm.c, v.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}

/// Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.
public func massBiot(hm: Measured, l: Measured, d: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    try check(rm_dimensional_mass_biot_u(hm.c, l.c, d.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.
public func massBiot(hm: MeasuredFloat, l: MeasuredFloat, d: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = Detail()
    try check(rm_dimensional_mass_biot_f32_u(hm.c, l.c, d.c, &out, &detail), detail)
    return MeasuredResultFloat(out)
}
