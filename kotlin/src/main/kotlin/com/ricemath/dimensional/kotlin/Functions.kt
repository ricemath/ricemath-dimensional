// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
// Each function calls the Java class Dimensional; no calculation is done here.
@file:Suppress("unused")

package com.ricemath.dimensional.kotlin

import com.ricemath.dimensional.Dimensional as J

/**
 * Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @return The reynolds value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun reynolds(rho: Double, v: Double, l: Double, mu: Double): Double =
    J.reynolds(rho, v, l, mu)

/**
 * Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.
 * This form uses single precision.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @return The reynolds value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun reynolds(rho: Float, v: Float, l: Float, mu: Float): Float =
    J.reynolds(rho, v, l, mu)

/**
 * Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @return The reynolds kinematic value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun reynoldsKinematic(v: Double, l: Double, nu: Double): Double =
    J.reynoldsKinematic(v, l, nu)

/**
 * Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.
 * This form uses single precision.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @return The reynolds kinematic value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun reynoldsKinematic(v: Float, l: Float, nu: Float): Float =
    J.reynoldsKinematic(v, l, nu)

/**
 * Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param c speed of sound; finite, greater than 0. (m/s)
 * @return The mach value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun mach(v: Double, c: Double): Double =
    J.mach(v, c)

/**
 * Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
 * This form uses single precision.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param c speed of sound; finite, greater than 0. (m/s)
 * @return The mach value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun mach(v: Float, c: Float): Float =
    J.mach(v, c)

/**
 * Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The froude value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun froude(v: Double, g: Double, l: Double): Double =
    J.froude(v, g, l)

/**
 * Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.
 * This form uses single precision.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The froude value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun froude(v: Float, g: Float, l: Float): Float =
    J.froude(v, g, l)

/**
 * Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.
 *
 * @param dp signed pressure difference; finite, any sign. (Pa)
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The euler value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun euler(dp: Double, rho: Double, v: Double): Double =
    J.euler(dp, rho, v)

/**
 * Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.
 * This form uses single precision.
 *
 * @param dp signed pressure difference; finite, any sign. (Pa)
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The euler value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun euler(dp: Float, rho: Float, v: Float): Float =
    J.euler(dp, rho, v)

/**
 * Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.
 *
 * @param f frequency; finite, 0 or greater. (Hz)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The strouhal value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun strouhal(f: Double, l: Double, v: Double): Double =
    J.strouhal(f, l, v)

/**
 * Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.
 * This form uses single precision.
 *
 * @param f frequency; finite, 0 or greater. (Hz)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The strouhal value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun strouhal(f: Float, l: Float, v: Float): Float =
    J.strouhal(f, l, v)

/**
 * Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
 *
 * @param lambda mean distance between molecular collisions; finite, greater than 0. (m)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The knudsen value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun knudsen(lambda: Double, l: Double): Double =
    J.knudsen(lambda, l)

/**
 * Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
 * This form uses single precision.
 *
 * @param lambda mean distance between molecular collisions; finite, greater than 0. (m)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The knudsen value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun knudsen(lambda: Float, l: Float): Float =
    J.knudsen(lambda, l)

/**
 * Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @return The weber value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun weber(rho: Double, v: Double, l: Double, sigma: Double): Double =
    J.weber(rho, v, l, sigma)

/**
 * Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.
 * This form uses single precision.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @return The weber value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun weber(rho: Float, v: Float, l: Float, sigma: Float): Float =
    J.weber(rho, v, l, sigma)

/**
 * Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.
 *
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @return The capillary value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun capillary(mu: Double, v: Double, sigma: Double): Double =
    J.capillary(mu, v, sigma)

/**
 * Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.
 * This form uses single precision.
 *
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @return The capillary value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun capillary(mu: Float, v: Float, sigma: Float): Float =
    J.capillary(mu, v, sigma)

/**
 * Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.
 *
 * @param drho signed density difference; finite, any sign. (kg/m³)
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @return The bond value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun bond(drho: Double, g: Double, l: Double, sigma: Double): Double =
    J.bond(drho, g, l, sigma)

/**
 * Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.
 * This form uses single precision.
 *
 * @param drho signed density difference; finite, any sign. (kg/m³)
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @return The bond value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun bond(drho: Float, g: Float, l: Float, sigma: Float): Float =
    J.bond(drho, g, l, sigma)

/**
 * Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.
 *
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @param k thermal conductivity; finite, greater than 0. (W/(m K))
 * @return The prandtl value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun prandtl(cp: Double, mu: Double, k: Double): Double =
    J.prandtl(cp, mu, k)

/**
 * Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.
 * This form uses single precision.
 *
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @param k thermal conductivity; finite, greater than 0. (W/(m K))
 * @return The prandtl value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun prandtl(cp: Float, mu: Float, k: Float): Float =
    J.prandtl(cp, mu, k)

/**
 * Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.
 *
 * @param h heat transfer coefficient; finite, 0 or greater. (W/(m² K))
 * @param l characteristic length; finite, greater than 0. (m)
 * @param k thermal conductivity of the fluid; finite, greater than 0. (W/(m K))
 * @return The nusselt value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun nusselt(h: Double, l: Double, k: Double): Double =
    J.nusselt(h, l, k)

/**
 * Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.
 * This form uses single precision.
 *
 * @param h heat transfer coefficient; finite, 0 or greater. (W/(m² K))
 * @param l characteristic length; finite, greater than 0. (m)
 * @param k thermal conductivity of the fluid; finite, greater than 0. (W/(m K))
 * @return The nusselt value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun nusselt(h: Float, l: Float, k: Float): Float =
    J.nusselt(h, l, k)

/**
 * Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.
 *
 * @param h heat transfer coefficient; finite, 0 or greater. (W/(m² K))
 * @param l characteristic length; finite, greater than 0. (m)
 * @param k thermal conductivity of the solid; finite, greater than 0. (W/(m K))
 * @return The biot value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun biot(h: Double, l: Double, k: Double): Double =
    J.biot(h, l, k)

/**
 * Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.
 * This form uses single precision.
 *
 * @param h heat transfer coefficient; finite, 0 or greater. (W/(m² K))
 * @param l characteristic length; finite, greater than 0. (m)
 * @param k thermal conductivity of the solid; finite, greater than 0. (W/(m K))
 * @return The biot value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun biot(h: Float, l: Float, k: Float): Float =
    J.biot(h, l, k)

/**
 * Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @return The peclet value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun peclet(v: Double, l: Double, alpha: Double): Double =
    J.peclet(v, l, alpha)

/**
 * Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.
 * This form uses single precision.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @return The peclet value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun peclet(v: Float, l: Float, alpha: Float): Float =
    J.peclet(v, l, alpha)

/**
 * Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.
 *
 * @param h heat transfer coefficient; finite, 0 or greater. (W/(m² K))
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @return The stanton value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun stanton(h: Double, rho: Double, v: Double, cp: Double): Double =
    J.stanton(h, rho, v, cp)

/**
 * Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.
 * This form uses single precision.
 *
 * @param h heat transfer coefficient; finite, 0 or greater. (W/(m² K))
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @return The stanton value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun stanton(h: Float, rho: Float, v: Float, cp: Float): Float =
    J.stanton(h, rho, v, cp)

/**
 * Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.
 *
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @param t elapsed time; finite, 0 or greater. (s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The fourier value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun fourier(alpha: Double, t: Double, l: Double): Double =
    J.fourier(alpha, t, l)

/**
 * Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.
 * This form uses single precision.
 *
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @param t elapsed time; finite, 0 or greater. (s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The fourier value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun fourier(alpha: Float, t: Float, l: Float): Float =
    J.fourier(alpha, t, l)

/**
 * Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.
 *
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @param d mass diffusivity; finite, greater than 0. (m²/s)
 * @return The schmidt value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun schmidt(nu: Double, d: Double): Double =
    J.schmidt(nu, d)

/**
 * Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.
 * This form uses single precision.
 *
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @param d mass diffusivity; finite, greater than 0. (m²/s)
 * @return The schmidt value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun schmidt(nu: Float, d: Float): Float =
    J.schmidt(nu, d)

/**
 * Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.
 *
 * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param d mass diffusivity; finite, greater than 0. (m²/s)
 * @return The sherwood value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun sherwood(hm: Double, l: Double, d: Double): Double =
    J.sherwood(hm, l, d)

/**
 * Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.
 * This form uses single precision.
 *
 * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param d mass diffusivity; finite, greater than 0. (m²/s)
 * @return The sherwood value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun sherwood(hm: Float, l: Float, d: Float): Float =
    J.sherwood(hm, l, d)

/**
 * Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.
 *
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @param d mass diffusivity; finite, greater than 0. (m²/s)
 * @return The lewis value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun lewis(alpha: Double, d: Double): Double =
    J.lewis(alpha, d)

/**
 * Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.
 * This form uses single precision.
 *
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @param d mass diffusivity; finite, greater than 0. (m²/s)
 * @return The lewis value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun lewis(alpha: Float, d: Float): Float =
    J.lewis(alpha, d)

/**
 * Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param d mass diffusivity; finite, greater than 0. (m²/s)
 * @return The mass peclet value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun massPeclet(v: Double, l: Double, d: Double): Double =
    J.massPeclet(v, l, d)

/**
 * Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.
 * This form uses single precision.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param d mass diffusivity; finite, greater than 0. (m²/s)
 * @return The mass peclet value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun massPeclet(v: Float, l: Float, d: Float): Float =
    J.massPeclet(v, l, d)

/**
 * Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param beta thermal expansion coefficient; finite, any sign. (1/K)
 * @param dt signed temperature difference; finite, any sign. (K)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @return The grashof value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun grashof(g: Double, beta: Double, dt: Double, l: Double, nu: Double): Double =
    J.grashof(g, beta, dt, l, nu)

/**
 * Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.
 * This form uses single precision.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param beta thermal expansion coefficient; finite, any sign. (1/K)
 * @param dt signed temperature difference; finite, any sign. (K)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @return The grashof value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun grashof(g: Float, beta: Float, dt: Float, l: Float, nu: Float): Float =
    J.grashof(g, beta, dt, l, nu)

/**
 * Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param beta thermal expansion coefficient; finite, any sign. (1/K)
 * @param dt signed temperature difference; finite, any sign. (K)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @return The rayleigh value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun rayleigh(g: Double, beta: Double, dt: Double, l: Double, nu: Double, alpha: Double): Double =
    J.rayleigh(g, beta, dt, l, nu, alpha)

/**
 * Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.
 * This form uses single precision.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param beta thermal expansion coefficient; finite, any sign. (1/K)
 * @param dt signed temperature difference; finite, any sign. (K)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @return The rayleigh value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun rayleigh(g: Float, beta: Float, dt: Float, l: Float, nu: Float, alpha: Float): Float =
    J.rayleigh(g, beta, dt, l, nu, alpha)

/**
 * Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param beta thermal expansion coefficient; finite, any sign. (1/K)
 * @param dt signed temperature difference; finite, any sign. (K)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The richardson value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun richardson(g: Double, beta: Double, dt: Double, l: Double, v: Double): Double =
    J.richardson(g, beta, dt, l, v)

/**
 * Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.
 * This form uses single precision.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param beta thermal expansion coefficient; finite, any sign. (1/K)
 * @param dt signed temperature difference; finite, any sign. (K)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The richardson value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun richardson(g: Float, beta: Float, dt: Float, l: Float, v: Float): Float =
    J.richardson(g, beta, dt, l, v)

/**
 * Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @param dt signed temperature difference; finite, any sign, but not 0. (K)
 * @return The eckert value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun eckert(v: Double, cp: Double, dt: Double): Double =
    J.eckert(v, cp, dt)

/**
 * Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.
 * This form uses single precision.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @param dt signed temperature difference; finite, any sign, but not 0. (K)
 * @return The eckert value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun eckert(v: Float, cp: Float, dt: Float): Float =
    J.eckert(v, cp, dt)

/**
 * Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param drho signed density difference; finite, any sign. (kg/m³)
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @return The archimedes value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun archimedes(rho: Double, drho: Double, g: Double, l: Double, mu: Double): Double =
    J.archimedes(rho, drho, g, l, mu)

/**
 * Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.
 * This form uses single precision.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param drho signed density difference; finite, any sign. (kg/m³)
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @return The archimedes value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun archimedes(rho: Float, drho: Float, g: Float, l: Float, mu: Float): Float =
    J.archimedes(rho, drho, g, l, mu)

/**
 * Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @return The galilei value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun galilei(g: Double, l: Double, nu: Double): Double =
    J.galilei(g, l, nu)

/**
 * Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.
 * This form uses single precision.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
 * @return The galilei value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun galilei(g: Float, l: Float, nu: Float): Float =
    J.galilei(g, l, nu)

/**
 * Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param mu dynamic viscosity; finite, 0 or greater. (Pa s)
 * @param drho signed density difference; finite, any sign. (kg/m³)
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @return The morton value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun morton(g: Double, mu: Double, drho: Double, rho: Double, sigma: Double): Double =
    J.morton(g, mu, drho, rho, sigma)

/**
 * Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.
 * This form uses single precision.
 *
 * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
 * @param mu dynamic viscosity; finite, 0 or greater. (Pa s)
 * @param drho signed density difference; finite, any sign. (kg/m³)
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @return The morton value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun morton(g: Float, mu: Float, drho: Float, rho: Float, sigma: Float): Float =
    J.morton(g, mu, drho, rho, sigma)

/**
 * Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.
 *
 * @param mu dynamic viscosity; finite, 0 or greater. (Pa s)
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The ohnesorge value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun ohnesorge(mu: Double, rho: Double, sigma: Double, l: Double): Double =
    J.ohnesorge(mu, rho, sigma, l)

/**
 * Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.
 * This form uses single precision.
 *
 * @param mu dynamic viscosity; finite, 0 or greater. (Pa s)
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param sigma surface tension; finite, greater than 0. (N/m)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The ohnesorge value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun ohnesorge(mu: Float, rho: Float, sigma: Float, l: Float): Float =
    J.ohnesorge(mu, rho, sigma, l)

/**
 * Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param d pipe diameter; finite, greater than 0. (m)
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @param dc coil diameter; finite, greater than 0. (m)
 * @return The dean value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun dean(rho: Double, v: Double, d: Double, mu: Double, dc: Double): Double =
    J.dean(rho, v, d, mu, dc)

/**
 * Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.
 * This form uses single precision.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param d pipe diameter; finite, greater than 0. (m)
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @param dc coil diameter; finite, greater than 0. (m)
 * @return The dean value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun dean(rho: Float, v: Float, d: Float, mu: Float, dc: Float): Float =
    J.dean(rho, v, d, mu, dc)

/**
 * Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param f Coriolis parameter, supplied directly; finite, greater than 0. (rad/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The rossby value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun rossby(v: Double, f: Double, l: Double): Double =
    J.rossby(v, f, l)

/**
 * Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.
 * This form uses single precision.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param f Coriolis parameter, supplied directly; finite, greater than 0. (rad/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The rossby value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun rossby(v: Float, f: Float, l: Float): Float =
    J.rossby(v, f, l)

/**
 * Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.
 *
 * @param nu kinematic viscosity; finite, 0 or greater. (m²/s)
 * @param f Coriolis parameter, supplied directly; finite, greater than 0. (rad/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The ekman value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun ekman(nu: Double, f: Double, l: Double): Double =
    J.ekman(nu, f, l)

/**
 * Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.
 * This form uses single precision.
 *
 * @param nu kinematic viscosity; finite, 0 or greater. (m²/s)
 * @param f Coriolis parameter, supplied directly; finite, greater than 0. (rad/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The ekman value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun ekman(nu: Float, f: Float, l: Float): Float =
    J.ekman(nu, f, l)

/**
 * Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param kBulk bulk modulus; finite, greater than 0. (Pa)
 * @return The cauchy value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun cauchy(rho: Double, v: Double, kBulk: Double): Double =
    J.cauchy(rho, v, kBulk)

/**
 * Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.
 * This form uses single precision.
 *
 * @param rho density; finite, greater than 0. (kg/m³)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param kBulk bulk modulus; finite, greater than 0. (Pa)
 * @return The cauchy value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun cauchy(rho: Float, v: Float, kBulk: Float): Float =
    J.cauchy(rho, v, kBulk)

/**
 * Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.
 *
 * @param tau particle relaxation time; finite, 0 or greater. (s)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The stokes number value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun stokesNumber(tau: Double, v: Double, l: Double): Double =
    J.stokesNumber(tau, v, l)

/**
 * Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.
 * This form uses single precision.
 *
 * @param tau particle relaxation time; finite, 0 or greater. (s)
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @return The stokes number value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun stokesNumber(tau: Float, v: Float, l: Float): Float =
    J.stokesNumber(tau, v, l)

/**
 * Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.
 *
 * @param b magnetic flux density; finite, 0 or greater. (T)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param sigmaE electrical conductivity; finite, 0 or greater. (S/m)
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @return The hartmann value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun hartmann(b: Double, l: Double, sigmaE: Double, mu: Double): Double =
    J.hartmann(b, l, sigmaE, mu)

/**
 * Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.
 * This form uses single precision.
 *
 * @param b magnetic flux density; finite, 0 or greater. (T)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param sigmaE electrical conductivity; finite, 0 or greater. (S/m)
 * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
 * @return The hartmann value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun hartmann(b: Float, l: Float, sigmaE: Float, mu: Float): Float =
    J.hartmann(b, l, sigmaE, mu)

/**
 * Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.
 *
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @param dt wall temperature minus saturation temperature; finite, any sign. (K)
 * @param hFg latent heat of vaporization; finite, greater than 0. (J/kg)
 * @return The jakob value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun jakob(cp: Double, dt: Double, hFg: Double): Double =
    J.jakob(cp, dt, hFg)

/**
 * Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.
 * This form uses single precision.
 *
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @param dt wall temperature minus saturation temperature; finite, any sign. (K)
 * @param hFg latent heat of vaporization; finite, greater than 0. (J/kg)
 * @return The jakob value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun jakob(cp: Float, dt: Float, hFg: Float): Float =
    J.jakob(cp, dt, hFg)

/**
 * Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.
 *
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @param dt signed temperature difference; finite, any sign. (K)
 * @param lF latent heat of melting; finite, greater than 0. (J/kg)
 * @return The stefan value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun stefan(cp: Double, dt: Double, lF: Double): Double =
    J.stefan(cp, dt, lF)

/**
 * Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.
 * This form uses single precision.
 *
 * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
 * @param dt signed temperature difference; finite, any sign. (K)
 * @param lF latent heat of melting; finite, greater than 0. (J/kg)
 * @return The stefan value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun stefan(cp: Float, dt: Float, lF: Float): Float =
    J.stefan(cp, dt, lF)

/**
 * Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param d pipe diameter; finite, greater than 0. (m)
 * @param x distance from the entrance; finite, greater than 0. (m)
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @return The graetz value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun graetz(v: Double, d: Double, x: Double, alpha: Double): Double =
    J.graetz(v, d, x, alpha)

/**
 * Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.
 * This form uses single precision.
 *
 * @param v flow speed; finite, 0 or greater. (m/s)
 * @param d pipe diameter; finite, greater than 0. (m)
 * @param x distance from the entrance; finite, greater than 0. (m)
 * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
 * @return The graetz value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun graetz(v: Float, d: Float, x: Float, alpha: Float): Float =
    J.graetz(v, d, x, alpha)

/**
 * Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.
 *
 * @param q heat flux at the surface; finite, 0 or greater. (W/m²)
 * @param massFlux mass flow per area; finite, greater than 0. (kg/(m² s))
 * @param hFg latent heat of vaporization; finite, greater than 0. (J/kg)
 * @return The boiling value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun boiling(q: Double, massFlux: Double, hFg: Double): Double =
    J.boiling(q, massFlux, hFg)

/**
 * Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.
 * This form uses single precision.
 *
 * @param q heat flux at the surface; finite, 0 or greater. (W/m²)
 * @param massFlux mass flow per area; finite, greater than 0. (kg/(m² s))
 * @param hFg latent heat of vaporization; finite, greater than 0. (J/kg)
 * @return The boiling value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun boiling(q: Float, massFlux: Float, hFg: Float): Float =
    J.boiling(q, massFlux, hFg)

/**
 * Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.
 *
 * @param k first-order reaction rate constant; finite, 0 or greater. (1/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The damkohler value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun damkohler(k: Double, l: Double, v: Double): Double =
    J.damkohler(k, l, v)

/**
 * Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.
 * This form uses single precision.
 *
 * @param k first-order reaction rate constant; finite, 0 or greater. (1/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The damkohler value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun damkohler(k: Float, l: Float, v: Float): Float =
    J.damkohler(k, l, v)

/**
 * Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.
 *
 * @param l characteristic length; finite, 0 or greater. (m)
 * @param k first-order reaction rate constant; finite, 0 or greater. (1/s)
 * @param d effective diffusivity inside the material; finite, greater than 0. (m²/s)
 * @return The thiele modulus value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun thieleModulus(l: Double, k: Double, d: Double): Double =
    J.thieleModulus(l, k, d)

/**
 * Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.
 * This form uses single precision.
 *
 * @param l characteristic length; finite, 0 or greater. (m)
 * @param k first-order reaction rate constant; finite, 0 or greater. (1/s)
 * @param d effective diffusivity inside the material; finite, greater than 0. (m²/s)
 * @return The thiele modulus value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun thieleModulus(l: Float, k: Float, d: Float): Float =
    J.thieleModulus(l, k, d)

/**
 * Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.
 *
 * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The mass stanton value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun massStanton(hm: Double, v: Double): Double =
    J.massStanton(hm, v)

/**
 * Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.
 * This form uses single precision.
 *
 * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
 * @param v flow speed; finite, greater than 0. (m/s)
 * @return The mass stanton value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun massStanton(hm: Float, v: Float): Float =
    J.massStanton(hm, v)

/**
 * Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.
 *
 * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param d diffusivity inside the solid; finite, greater than 0. (m²/s)
 * @return The mass biot value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun massBiot(hm: Double, l: Double, d: Double): Double =
    J.massBiot(hm, l, d)

/**
 * Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.
 * This form uses single precision.
 *
 * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
 * @param l characteristic length; finite, greater than 0. (m)
 * @param d diffusivity inside the solid; finite, greater than 0. (m²/s)
 * @return The mass biot value (unit 1)
 * @throws DimensionalException when an input breaks its rule or the result overflows the float type
 */
fun massBiot(hm: Float, l: Float, d: Float): Float =
    J.massBiot(hm, l, d)

/**
 * Reduces the variables to echelon form.
 *
 * @param vars the dimension of each variable, 1 to 16 of them
 * @return the reduced matrix
 * @throws DimensionalException when an input breaks a rule
 */
fun echelonForm(vars: Array<Dimension>): Echelon =
    J.echelonForm(vars)

/**
 * Counts the independent variables.
 *
 * @param vars the dimension of each variable, 1 to 16 of them
 * @return the rank
 * @throws DimensionalException when an input breaks a rule
 */
fun rank(vars: Array<Dimension>): Int =
    J.rank(vars)

/**
 * Multiplies the variables, each raised to a whole power.
 *
 * @param vars the dimension of each variable
 * @param exponents one power for each variable
 * @return the dimension of the product
 * @throws DimensionalException when an input breaks a rule or an exponent overflows
 */
fun productDimension(vars: Array<Dimension>, exponents: LongArray): Dimension =
    J.productDimension(vars, exponents)

/**
 * Finds independent lists of powers whose products have no units.
 *
 * @param vars the dimension of each variable
 * @return one list of powers for each basis vector, each with one power for every variable
 * @throws DimensionalException when an input breaks a rule
 */
fun nullspaceBasis(vars: Array<Dimension>): Array<LongArray> =
    J.nullspaceBasis(vars)

/**
 * Chooses repeating variables in the order of the variables.
 *
 * @param vars the dimension of each variable
 * @return the positions of the chosen variables
 * @throws DimensionalException when an input breaks a rule
 */
fun defaultRepeating(vars: Array<Dimension>): IntArray =
    J.defaultRepeating(vars)

/**
 * Chooses repeating variables in an order that you prefer.
 *
 * @param vars the dimension of each variable
 * @param order the positions of the variables, most preferred first
 * @return the positions of the chosen variables
 * @throws DimensionalException when an input breaks a rule
 */
fun repeatingByPreference(vars: Array<Dimension>, order: IntArray): IntArray =
    J.repeatingByPreference(vars, order)

/**
 * Tells whether chosen variables can repeat in every pi group.
 *
 * @param vars the dimension of each variable
 * @param repeating the positions of the chosen variables
 * @return true when the chosen variables are independent and cancel the units of the others
 * @throws DimensionalException when an input breaks a rule
 */
fun isRepeatingSet(vars: Array<Dimension>, repeating: IntArray): Boolean =
    J.isRepeatingSet(vars, repeating)

/**
 * Finds the pi groups for chosen repeating variables.
 *
 * @param vars the dimension of each variable
 * @param repeating the positions of the repeating variables
 * @return one group for each pi group, each with one power for every variable
 * @throws DimensionalException when an input breaks a rule
 */
fun piGroups(vars: Array<Dimension>, repeating: IntArray): Array<Array<Rational>> =
    J.piGroups(vars, repeating)

/**
 * Computes the value of a pi group.
 *
 * @param group one power for every value
 * @param values the measured values
 * @return the value of the group
 * @throws DimensionalException when an input breaks a rule or the result overflows
 */
fun piValue(group: Array<Rational>, values: DoubleArray): Double =
    J.piValue(group, values)

/**
 * Computes the value of a pi group in single precision.
 *
 * @param group one power for every value
 * @param values the measured values
 * @return the value of the group
 * @throws DimensionalException when an input breaks a rule or the result overflows
 */
fun piValue(group: Array<Rational>, values: FloatArray): Float =
    J.piValue(group, values)

/**
 * Finds the value of one unknown in a prototype so that a pi group equals the group of a model.
 *
 * @param group one power for every value
 * @param model the values of the model
 * @param prototype the values of the prototype; the value at the unknown position is ignored
 * @param unknown the position of the unknown value
 * @return the value of the unknown
 * @throws DimensionalException when an input breaks a rule or the result overflows
 */
fun prototypeValue(group: Array<Rational>, model: DoubleArray, prototype: DoubleArray, unknown: Int): Double =
    J.prototypeValue(group, model, prototype, unknown)

/**
 * Finds the value of one unknown in a prototype in single precision.
 *
 * @param group one power for every value
 * @param model the values of the model
 * @param prototype the values of the prototype; the value at the unknown position is ignored
 * @param unknown the position of the unknown value
 * @return the value of the unknown
 * @throws DimensionalException when an input breaks a rule or the result overflows
 */
fun prototypeValue(group: Array<Rational>, model: FloatArray, prototype: FloatArray, unknown: Int): Float =
    J.prototypeValue(group, model, prototype, unknown)

/**
 * Multiplies two dimensions.
 *
 * @param a the first dimension
 * @param b the second dimension
 * @return the dimension of the product
 * @throws DimensionalException when an exponent overflows
 */
fun dimensionProduct(a: Dimension, b: Dimension): Dimension =
    J.dimensionProduct(a, b)

/**
 * Divides one dimension by another.
 *
 * @param a the dimension on top
 * @param b the dimension below
 * @return the dimension of the quotient
 * @throws DimensionalException when an exponent overflows
 */
fun dimensionQuotient(a: Dimension, b: Dimension): Dimension =
    J.dimensionQuotient(a, b)

/**
 * Raises a dimension to a whole power.
 *
 * @param a the dimension
 * @param k the power
 * @return the dimension of the power
 * @throws DimensionalException when an exponent overflows
 */
fun dimensionPower(a: Dimension, k: Int): Dimension =
    J.dimensionPower(a, k)

/**
 * Makes a fraction in lowest terms.
 *
 * @param num the numerator
 * @param den the denominator
 * @return the fraction
 * @throws DimensionalException when the denominator is 0 or the fraction does not fit
 */
fun rationalNew(num: Long, den: Long): Rational =
    J.rationalNew(num, den)

/**
 * Adds two fractions.
 *
 * @param a the first fraction
 * @param b the second fraction
 * @return the sum
 * @throws DimensionalException when the sum does not fit
 */
fun rationalCheckedAdd(a: Rational, b: Rational): Rational =
    J.rationalCheckedAdd(a, b)

/**
 * Subtracts one fraction from another.
 *
 * @param a the first fraction
 * @param b the fraction to subtract
 * @return the difference
 * @throws DimensionalException when the difference does not fit
 */
fun rationalCheckedSub(a: Rational, b: Rational): Rational =
    J.rationalCheckedSub(a, b)

/**
 * Multiplies two fractions.
 *
 * @param a the first fraction
 * @param b the second fraction
 * @return the product
 * @throws DimensionalException when the product does not fit
 */
fun rationalCheckedMul(a: Rational, b: Rational): Rational =
    J.rationalCheckedMul(a, b)

/**
 * Divides one fraction by another.
 *
 * @param a the fraction on top
 * @param b the fraction below
 * @return the quotient
 * @throws DimensionalException when `b` is 0 or the quotient does not fit
 */
fun rationalCheckedDiv(a: Rational, b: Rational): Rational =
    J.rationalCheckedDiv(a, b)

/**
 * Changes the sign of a fraction.
 *
 * @param a the fraction
 * @return the negative of the fraction
 * @throws DimensionalException when the result does not fit
 */
fun rationalCheckedNeg(a: Rational): Rational =
    J.rationalCheckedNeg(a)

/**
 * Writes a dimension as text, such as `L M^-1`.
 *
 * @param dimension the dimension
 * @return the text
 * @throws DimensionalException when an input breaks a rule
 */
fun formatDimension(dimension: Dimension): String =
    J.formatDimension(dimension)

/**
 * Reads a dimension from text.
 *
 * @param text the text, such as `L M^-1`
 * @return the dimension
 * @throws DimensionalException when the text is not a dimension or an exponent overflows
 */
fun parseDimension(text: String): Dimension =
    J.parseDimension(text)

/**
 * Looks up a named number by its symbol.
 *
 * @param symbol the symbol, such as `Re`
 * @return the entry of the catalog
 * @throws DimensionalException when the catalog has no such symbol
 */
fun find(symbol: String): NamedNumber =
    J.find(symbol)

/**
 * Reads one entry of the catalog.
 *
 * @param index the position, from 0 to `catalogLen() - 1`
 * @return the entry
 * @throws DimensionalException when the position is out of range
 */
fun catalog(index: Int): NamedNumber =
    J.catalog(index)

/**
 * Counts the entries of the catalog.
 *
 * @return the count
 */
fun catalogLen(): Int =
    J.catalogLen()

/**
 * Gives the version of the C library.
 *
 * @return the version text
 */
fun version(): String =
    J.version()

/**
 * Propagates the uncertainty of the inputs of [reynolds] through it.
 * The inputs are independent. Inputs are in the order of the plain call: rho, v, l, mu.
 *
 * @param rho the measured input
 * @param v the measured input
 * @param l the measured input
 * @param mu the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun reynolds(rho: Measured, v: Measured, l: Measured, mu: Measured): UncertainValue =
    J.reynolds(rho, v, l, mu).toUncertainValue()

/**
 * Propagates uncertainty through [reynolds] with arrays and a correlation matrix.
 *
 * @param value the 4 values in plain order
 * @param stdDev the 4 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun reynoldsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.reynoldsPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [reynoldsKinematic] through it.
 * The inputs are independent. Inputs are in the order of the plain call: v, l, nu.
 *
 * @param v the measured input
 * @param l the measured input
 * @param nu the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun reynoldsKinematic(v: Measured, l: Measured, nu: Measured): UncertainValue =
    J.reynoldsKinematic(v, l, nu).toUncertainValue()

/**
 * Propagates uncertainty through [reynoldsKinematic] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun reynoldsKinematicPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.reynoldsKinematicPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [mach] through it.
 * The inputs are independent. Inputs are in the order of the plain call: v, c.
 *
 * @param v the measured input
 * @param c the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun mach(v: Measured, c: Measured): UncertainValue =
    J.mach(v, c).toUncertainValue()

/**
 * Propagates uncertainty through [mach] with arrays and a correlation matrix.
 *
 * @param value the 2 values in plain order
 * @param stdDev the 2 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun machPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.machPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [froude] through it.
 * The inputs are independent. Inputs are in the order of the plain call: v, g, l.
 *
 * @param v the measured input
 * @param g the measured input
 * @param l the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun froude(v: Measured, g: Measured, l: Measured): UncertainValue =
    J.froude(v, g, l).toUncertainValue()

/**
 * Propagates uncertainty through [froude] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun froudePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.froudePropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [euler] through it.
 * The inputs are independent. Inputs are in the order of the plain call: dp, rho, v.
 *
 * @param dp the measured input
 * @param rho the measured input
 * @param v the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun euler(dp: Measured, rho: Measured, v: Measured): UncertainValue =
    J.euler(dp, rho, v).toUncertainValue()

/**
 * Propagates uncertainty through [euler] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun eulerPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.eulerPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [strouhal] through it.
 * The inputs are independent. Inputs are in the order of the plain call: f, l, v.
 *
 * @param f the measured input
 * @param l the measured input
 * @param v the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun strouhal(f: Measured, l: Measured, v: Measured): UncertainValue =
    J.strouhal(f, l, v).toUncertainValue()

/**
 * Propagates uncertainty through [strouhal] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun strouhalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.strouhalPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [knudsen] through it.
 * The inputs are independent. Inputs are in the order of the plain call: lambda, l.
 *
 * @param lambda the measured input
 * @param l the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun knudsen(lambda: Measured, l: Measured): UncertainValue =
    J.knudsen(lambda, l).toUncertainValue()

/**
 * Propagates uncertainty through [knudsen] with arrays and a correlation matrix.
 *
 * @param value the 2 values in plain order
 * @param stdDev the 2 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun knudsenPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.knudsenPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [weber] through it.
 * The inputs are independent. Inputs are in the order of the plain call: rho, v, l, sigma.
 *
 * @param rho the measured input
 * @param v the measured input
 * @param l the measured input
 * @param sigma the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun weber(rho: Measured, v: Measured, l: Measured, sigma: Measured): UncertainValue =
    J.weber(rho, v, l, sigma).toUncertainValue()

/**
 * Propagates uncertainty through [weber] with arrays and a correlation matrix.
 *
 * @param value the 4 values in plain order
 * @param stdDev the 4 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun weberPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.weberPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [capillary] through it.
 * The inputs are independent. Inputs are in the order of the plain call: mu, v, sigma.
 *
 * @param mu the measured input
 * @param v the measured input
 * @param sigma the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun capillary(mu: Measured, v: Measured, sigma: Measured): UncertainValue =
    J.capillary(mu, v, sigma).toUncertainValue()

/**
 * Propagates uncertainty through [capillary] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun capillaryPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.capillaryPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [bond] through it.
 * The inputs are independent. Inputs are in the order of the plain call: drho, g, l, sigma.
 *
 * @param drho the measured input
 * @param g the measured input
 * @param l the measured input
 * @param sigma the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun bond(drho: Measured, g: Measured, l: Measured, sigma: Measured): UncertainValue =
    J.bond(drho, g, l, sigma).toUncertainValue()

/**
 * Propagates uncertainty through [bond] with arrays and a correlation matrix.
 *
 * @param value the 4 values in plain order
 * @param stdDev the 4 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun bondPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.bondPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [prandtl] through it.
 * The inputs are independent. Inputs are in the order of the plain call: cp, mu, k.
 *
 * @param cp the measured input
 * @param mu the measured input
 * @param k the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun prandtl(cp: Measured, mu: Measured, k: Measured): UncertainValue =
    J.prandtl(cp, mu, k).toUncertainValue()

/**
 * Propagates uncertainty through [prandtl] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun prandtlPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.prandtlPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [nusselt] through it.
 * The inputs are independent. Inputs are in the order of the plain call: h, l, k.
 *
 * @param h the measured input
 * @param l the measured input
 * @param k the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun nusselt(h: Measured, l: Measured, k: Measured): UncertainValue =
    J.nusselt(h, l, k).toUncertainValue()

/**
 * Propagates uncertainty through [nusselt] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun nusseltPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.nusseltPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [biot] through it.
 * The inputs are independent. Inputs are in the order of the plain call: h, l, k.
 *
 * @param h the measured input
 * @param l the measured input
 * @param k the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun biot(h: Measured, l: Measured, k: Measured): UncertainValue =
    J.biot(h, l, k).toUncertainValue()

/**
 * Propagates uncertainty through [biot] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun biotPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.biotPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [peclet] through it.
 * The inputs are independent. Inputs are in the order of the plain call: v, l, alpha.
 *
 * @param v the measured input
 * @param l the measured input
 * @param alpha the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun peclet(v: Measured, l: Measured, alpha: Measured): UncertainValue =
    J.peclet(v, l, alpha).toUncertainValue()

/**
 * Propagates uncertainty through [peclet] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun pecletPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.pecletPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [stanton] through it.
 * The inputs are independent. Inputs are in the order of the plain call: h, rho, v, cp.
 *
 * @param h the measured input
 * @param rho the measured input
 * @param v the measured input
 * @param cp the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun stanton(h: Measured, rho: Measured, v: Measured, cp: Measured): UncertainValue =
    J.stanton(h, rho, v, cp).toUncertainValue()

/**
 * Propagates uncertainty through [stanton] with arrays and a correlation matrix.
 *
 * @param value the 4 values in plain order
 * @param stdDev the 4 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun stantonPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.stantonPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [fourier] through it.
 * The inputs are independent. Inputs are in the order of the plain call: alpha, t, l.
 *
 * @param alpha the measured input
 * @param t the measured input
 * @param l the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun fourier(alpha: Measured, t: Measured, l: Measured): UncertainValue =
    J.fourier(alpha, t, l).toUncertainValue()

/**
 * Propagates uncertainty through [fourier] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun fourierPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.fourierPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [schmidt] through it.
 * The inputs are independent. Inputs are in the order of the plain call: nu, d.
 *
 * @param nu the measured input
 * @param d the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun schmidt(nu: Measured, d: Measured): UncertainValue =
    J.schmidt(nu, d).toUncertainValue()

/**
 * Propagates uncertainty through [schmidt] with arrays and a correlation matrix.
 *
 * @param value the 2 values in plain order
 * @param stdDev the 2 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun schmidtPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.schmidtPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [sherwood] through it.
 * The inputs are independent. Inputs are in the order of the plain call: hm, l, d.
 *
 * @param hm the measured input
 * @param l the measured input
 * @param d the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun sherwood(hm: Measured, l: Measured, d: Measured): UncertainValue =
    J.sherwood(hm, l, d).toUncertainValue()

/**
 * Propagates uncertainty through [sherwood] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun sherwoodPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.sherwoodPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [lewis] through it.
 * The inputs are independent. Inputs are in the order of the plain call: alpha, d.
 *
 * @param alpha the measured input
 * @param d the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun lewis(alpha: Measured, d: Measured): UncertainValue =
    J.lewis(alpha, d).toUncertainValue()

/**
 * Propagates uncertainty through [lewis] with arrays and a correlation matrix.
 *
 * @param value the 2 values in plain order
 * @param stdDev the 2 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun lewisPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.lewisPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [massPeclet] through it.
 * The inputs are independent. Inputs are in the order of the plain call: v, l, d.
 *
 * @param v the measured input
 * @param l the measured input
 * @param d the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun massPeclet(v: Measured, l: Measured, d: Measured): UncertainValue =
    J.massPeclet(v, l, d).toUncertainValue()

/**
 * Propagates uncertainty through [massPeclet] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun massPecletPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.massPecletPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [grashof] through it.
 * The inputs are independent. Inputs are in the order of the plain call: g, beta, dt, l, nu.
 *
 * @param g the measured input
 * @param beta the measured input
 * @param dt the measured input
 * @param l the measured input
 * @param nu the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun grashof(g: Measured, beta: Measured, dt: Measured, l: Measured, nu: Measured): UncertainValue =
    J.grashof(g, beta, dt, l, nu).toUncertainValue()

/**
 * Propagates uncertainty through [grashof] with arrays and a correlation matrix.
 *
 * @param value the 5 values in plain order
 * @param stdDev the 5 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun grashofPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.grashofPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [rayleigh] through it.
 * The inputs are independent. Inputs are in the order of the plain call: g, beta, dt, l, nu, alpha.
 *
 * @param g the measured input
 * @param beta the measured input
 * @param dt the measured input
 * @param l the measured input
 * @param nu the measured input
 * @param alpha the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun rayleigh(g: Measured, beta: Measured, dt: Measured, l: Measured, nu: Measured, alpha: Measured): UncertainValue =
    J.rayleigh(g, beta, dt, l, nu, alpha).toUncertainValue()

/**
 * Propagates uncertainty through [rayleigh] with arrays and a correlation matrix.
 *
 * @param value the 6 values in plain order
 * @param stdDev the 6 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 6 by 6 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun rayleighPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.rayleighPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [richardson] through it.
 * The inputs are independent. Inputs are in the order of the plain call: g, beta, dt, l, v.
 *
 * @param g the measured input
 * @param beta the measured input
 * @param dt the measured input
 * @param l the measured input
 * @param v the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun richardson(g: Measured, beta: Measured, dt: Measured, l: Measured, v: Measured): UncertainValue =
    J.richardson(g, beta, dt, l, v).toUncertainValue()

/**
 * Propagates uncertainty through [richardson] with arrays and a correlation matrix.
 *
 * @param value the 5 values in plain order
 * @param stdDev the 5 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun richardsonPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.richardsonPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [eckert] through it.
 * The inputs are independent. Inputs are in the order of the plain call: v, cp, dt.
 *
 * @param v the measured input
 * @param cp the measured input
 * @param dt the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun eckert(v: Measured, cp: Measured, dt: Measured): UncertainValue =
    J.eckert(v, cp, dt).toUncertainValue()

/**
 * Propagates uncertainty through [eckert] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun eckertPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.eckertPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [archimedes] through it.
 * The inputs are independent. Inputs are in the order of the plain call: rho, drho, g, l, mu.
 *
 * @param rho the measured input
 * @param drho the measured input
 * @param g the measured input
 * @param l the measured input
 * @param mu the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun archimedes(rho: Measured, drho: Measured, g: Measured, l: Measured, mu: Measured): UncertainValue =
    J.archimedes(rho, drho, g, l, mu).toUncertainValue()

/**
 * Propagates uncertainty through [archimedes] with arrays and a correlation matrix.
 *
 * @param value the 5 values in plain order
 * @param stdDev the 5 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun archimedesPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.archimedesPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [galilei] through it.
 * The inputs are independent. Inputs are in the order of the plain call: g, l, nu.
 *
 * @param g the measured input
 * @param l the measured input
 * @param nu the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun galilei(g: Measured, l: Measured, nu: Measured): UncertainValue =
    J.galilei(g, l, nu).toUncertainValue()

/**
 * Propagates uncertainty through [galilei] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun galileiPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.galileiPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [morton] through it.
 * The inputs are independent. Inputs are in the order of the plain call: g, mu, drho, rho, sigma.
 *
 * @param g the measured input
 * @param mu the measured input
 * @param drho the measured input
 * @param rho the measured input
 * @param sigma the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun morton(g: Measured, mu: Measured, drho: Measured, rho: Measured, sigma: Measured): UncertainValue =
    J.morton(g, mu, drho, rho, sigma).toUncertainValue()

/**
 * Propagates uncertainty through [morton] with arrays and a correlation matrix.
 *
 * @param value the 5 values in plain order
 * @param stdDev the 5 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun mortonPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.mortonPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [ohnesorge] through it.
 * The inputs are independent. Inputs are in the order of the plain call: mu, rho, sigma, l.
 *
 * @param mu the measured input
 * @param rho the measured input
 * @param sigma the measured input
 * @param l the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun ohnesorge(mu: Measured, rho: Measured, sigma: Measured, l: Measured): UncertainValue =
    J.ohnesorge(mu, rho, sigma, l).toUncertainValue()

/**
 * Propagates uncertainty through [ohnesorge] with arrays and a correlation matrix.
 *
 * @param value the 4 values in plain order
 * @param stdDev the 4 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun ohnesorgePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.ohnesorgePropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [dean] through it.
 * The inputs are independent. Inputs are in the order of the plain call: rho, v, d, mu, dc.
 *
 * @param rho the measured input
 * @param v the measured input
 * @param d the measured input
 * @param mu the measured input
 * @param dc the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun dean(rho: Measured, v: Measured, d: Measured, mu: Measured, dc: Measured): UncertainValue =
    J.dean(rho, v, d, mu, dc).toUncertainValue()

/**
 * Propagates uncertainty through [dean] with arrays and a correlation matrix.
 *
 * @param value the 5 values in plain order
 * @param stdDev the 5 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun deanPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.deanPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [rossby] through it.
 * The inputs are independent. Inputs are in the order of the plain call: v, f, l.
 *
 * @param v the measured input
 * @param f the measured input
 * @param l the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun rossby(v: Measured, f: Measured, l: Measured): UncertainValue =
    J.rossby(v, f, l).toUncertainValue()

/**
 * Propagates uncertainty through [rossby] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun rossbyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.rossbyPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [ekman] through it.
 * The inputs are independent. Inputs are in the order of the plain call: nu, f, l.
 *
 * @param nu the measured input
 * @param f the measured input
 * @param l the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun ekman(nu: Measured, f: Measured, l: Measured): UncertainValue =
    J.ekman(nu, f, l).toUncertainValue()

/**
 * Propagates uncertainty through [ekman] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun ekmanPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.ekmanPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [cauchy] through it.
 * The inputs are independent. Inputs are in the order of the plain call: rho, v, kBulk.
 *
 * @param rho the measured input
 * @param v the measured input
 * @param kBulk the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun cauchy(rho: Measured, v: Measured, kBulk: Measured): UncertainValue =
    J.cauchy(rho, v, kBulk).toUncertainValue()

/**
 * Propagates uncertainty through [cauchy] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun cauchyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.cauchyPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [stokesNumber] through it.
 * The inputs are independent. Inputs are in the order of the plain call: tau, v, l.
 *
 * @param tau the measured input
 * @param v the measured input
 * @param l the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun stokesNumber(tau: Measured, v: Measured, l: Measured): UncertainValue =
    J.stokesNumber(tau, v, l).toUncertainValue()

/**
 * Propagates uncertainty through [stokesNumber] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun stokesNumberPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.stokesNumberPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [hartmann] through it.
 * The inputs are independent. Inputs are in the order of the plain call: b, l, sigmaE, mu.
 *
 * @param b the measured input
 * @param l the measured input
 * @param sigmaE the measured input
 * @param mu the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun hartmann(b: Measured, l: Measured, sigmaE: Measured, mu: Measured): UncertainValue =
    J.hartmann(b, l, sigmaE, mu).toUncertainValue()

/**
 * Propagates uncertainty through [hartmann] with arrays and a correlation matrix.
 *
 * @param value the 4 values in plain order
 * @param stdDev the 4 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun hartmannPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.hartmannPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [jakob] through it.
 * The inputs are independent. Inputs are in the order of the plain call: cp, dt, hFg.
 *
 * @param cp the measured input
 * @param dt the measured input
 * @param hFg the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun jakob(cp: Measured, dt: Measured, hFg: Measured): UncertainValue =
    J.jakob(cp, dt, hFg).toUncertainValue()

/**
 * Propagates uncertainty through [jakob] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun jakobPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.jakobPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [stefan] through it.
 * The inputs are independent. Inputs are in the order of the plain call: cp, dt, lF.
 *
 * @param cp the measured input
 * @param dt the measured input
 * @param lF the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun stefan(cp: Measured, dt: Measured, lF: Measured): UncertainValue =
    J.stefan(cp, dt, lF).toUncertainValue()

/**
 * Propagates uncertainty through [stefan] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun stefanPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.stefanPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [graetz] through it.
 * The inputs are independent. Inputs are in the order of the plain call: v, d, x, alpha.
 *
 * @param v the measured input
 * @param d the measured input
 * @param x the measured input
 * @param alpha the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun graetz(v: Measured, d: Measured, x: Measured, alpha: Measured): UncertainValue =
    J.graetz(v, d, x, alpha).toUncertainValue()

/**
 * Propagates uncertainty through [graetz] with arrays and a correlation matrix.
 *
 * @param value the 4 values in plain order
 * @param stdDev the 4 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun graetzPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.graetzPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [boiling] through it.
 * The inputs are independent. Inputs are in the order of the plain call: q, massFlux, hFg.
 *
 * @param q the measured input
 * @param massFlux the measured input
 * @param hFg the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun boiling(q: Measured, massFlux: Measured, hFg: Measured): UncertainValue =
    J.boiling(q, massFlux, hFg).toUncertainValue()

/**
 * Propagates uncertainty through [boiling] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun boilingPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.boilingPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [damkohler] through it.
 * The inputs are independent. Inputs are in the order of the plain call: k, l, v.
 *
 * @param k the measured input
 * @param l the measured input
 * @param v the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun damkohler(k: Measured, l: Measured, v: Measured): UncertainValue =
    J.damkohler(k, l, v).toUncertainValue()

/**
 * Propagates uncertainty through [damkohler] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun damkohlerPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.damkohlerPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [thieleModulus] through it.
 * The inputs are independent. Inputs are in the order of the plain call: l, k, d.
 *
 * @param l the measured input
 * @param k the measured input
 * @param d the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun thieleModulus(l: Measured, k: Measured, d: Measured): UncertainValue =
    J.thieleModulus(l, k, d).toUncertainValue()

/**
 * Propagates uncertainty through [thieleModulus] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun thieleModulusPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.thieleModulusPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [massStanton] through it.
 * The inputs are independent. Inputs are in the order of the plain call: hm, v.
 *
 * @param hm the measured input
 * @param v the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun massStanton(hm: Measured, v: Measured): UncertainValue =
    J.massStanton(hm, v).toUncertainValue()

/**
 * Propagates uncertainty through [massStanton] with arrays and a correlation matrix.
 *
 * @param value the 2 values in plain order
 * @param stdDev the 2 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun massStantonPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.massStantonPropagate(value, stdDev, corr).toUncertainValue()

/**
 * Propagates the uncertainty of the inputs of [massBiot] through it.
 * The inputs are independent. Inputs are in the order of the plain call: hm, l, d.
 *
 * @param hm the measured input
 * @param l the measured input
 * @param d the measured input
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun massBiot(hm: Measured, l: Measured, d: Measured): UncertainValue =
    J.massBiot(hm, l, d).toUncertainValue()

/**
 * Propagates uncertainty through [massBiot] with arrays and a correlation matrix.
 *
 * @param value the 3 values in plain order
 * @param stdDev the 3 standard deviations in plain order
 * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
 * @return the value, the standard deviation, the gradient and the notes
 * @throws DimensionalException when an input breaks its rule or the C library rejects the call
 */
fun massBiotPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainValue =
    J.massBiotPropagate(value, stdDev, corr).toUncertainValue()
