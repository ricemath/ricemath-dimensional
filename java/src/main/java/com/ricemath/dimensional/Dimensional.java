package com.ricemath.dimensional;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;

/**
 * The functions of the library. Every method is static and safe to call from more than one thread.
 *
 * <p>A method that the C library rejects throws {@link DimensionalException}. Each call uses its own
 * confined arena and keeps no memory after it returns. The C library is found as described in
 * {@link DimensionalException}'s package page and in the user page: first the system property
 * {@code ricemath.dimensional.lib}, then the environment variable {@code RICEMATH_DIMENSIONAL_LIB},
 * then a library packed in the jar, then the system library path.
 */
public final class Dimensional {

  private Dimensional() {}

  private static int size(long value) {
    return (int) value;
  }

  // ---- generated scalar functions ----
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
  public static double reynolds(double rho, double v, double l, double mu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_reynolds", "SDDDDPP", rho, v, l, mu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float reynolds(float rho, float v, float l, float mu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_reynolds_f32", "SFFFFPP", rho, v, l, mu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.
   *
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
   * @return The reynolds kinematic value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double reynoldsKinematic(double v, double l, double nu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_reynolds_kinematic", "SDDDPP", v, l, nu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float reynoldsKinematic(float v, float l, float nu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_reynolds_kinematic_f32", "SFFFPP", v, l, nu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
   *
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param c speed of sound; finite, greater than 0. (m/s)
   * @return The mach value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double mach(double v, double c) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_mach", "SDDPP", v, c, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

  /**
   * Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
   * This form uses single precision.
   *
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param c speed of sound; finite, greater than 0. (m/s)
   * @return The mach value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static float mach(float v, float c) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_mach_f32", "SFFPP", v, c, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.
   *
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
   * @param l characteristic length; finite, greater than 0. (m)
   * @return The froude value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double froude(double v, double g, double l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_froude", "SDDDPP", v, g, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float froude(float v, float g, float l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_froude_f32", "SFFFPP", v, g, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.
   *
   * @param dp signed pressure difference; finite, any sign. (Pa)
   * @param rho density; finite, greater than 0. (kg/m³)
   * @param v flow speed; finite, greater than 0. (m/s)
   * @return The euler value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double euler(double dp, double rho, double v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_euler", "SDDDPP", dp, rho, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float euler(float dp, float rho, float v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_euler_f32", "SFFFPP", dp, rho, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.
   *
   * @param f frequency; finite, 0 or greater. (Hz)
   * @param l characteristic length; finite, greater than 0. (m)
   * @param v flow speed; finite, greater than 0. (m/s)
   * @return The strouhal value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double strouhal(double f, double l, double v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_strouhal", "SDDDPP", f, l, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float strouhal(float f, float l, float v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_strouhal_f32", "SFFFPP", f, l, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
   *
   * @param lambda mean distance between molecular collisions; finite, greater than 0. (m)
   * @param l characteristic length; finite, greater than 0. (m)
   * @return The knudsen value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double knudsen(double lambda, double l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_knudsen", "SDDPP", lambda, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

  /**
   * Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
   * This form uses single precision.
   *
   * @param lambda mean distance between molecular collisions; finite, greater than 0. (m)
   * @param l characteristic length; finite, greater than 0. (m)
   * @return The knudsen value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static float knudsen(float lambda, float l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_knudsen_f32", "SFFPP", lambda, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double weber(double rho, double v, double l, double sigma) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_weber", "SDDDDPP", rho, v, l, sigma, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float weber(float rho, float v, float l, float sigma) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_weber_f32", "SFFFFPP", rho, v, l, sigma, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.
   *
   * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param sigma surface tension; finite, greater than 0. (N/m)
   * @return The capillary value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double capillary(double mu, double v, double sigma) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_capillary", "SDDDPP", mu, v, sigma, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float capillary(float mu, float v, float sigma) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_capillary_f32", "SFFFPP", mu, v, sigma, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double bond(double drho, double g, double l, double sigma) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_bond", "SDDDDPP", drho, g, l, sigma, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float bond(float drho, float g, float l, float sigma) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_bond_f32", "SFFFFPP", drho, g, l, sigma, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.
   *
   * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
   * @param mu dynamic viscosity; finite, greater than 0. (Pa s)
   * @param k thermal conductivity; finite, greater than 0. (W/(m K))
   * @return The prandtl value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double prandtl(double cp, double mu, double k) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_prandtl", "SDDDPP", cp, mu, k, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float prandtl(float cp, float mu, float k) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_prandtl_f32", "SFFFPP", cp, mu, k, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.
   *
   * @param h heat transfer coefficient; finite, 0 or greater. (W/(m² K))
   * @param l characteristic length; finite, greater than 0. (m)
   * @param k thermal conductivity of the fluid; finite, greater than 0. (W/(m K))
   * @return The nusselt value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double nusselt(double h, double l, double k) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_nusselt", "SDDDPP", h, l, k, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float nusselt(float h, float l, float k) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_nusselt_f32", "SFFFPP", h, l, k, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.
   *
   * @param h heat transfer coefficient; finite, 0 or greater. (W/(m² K))
   * @param l characteristic length; finite, greater than 0. (m)
   * @param k thermal conductivity of the solid; finite, greater than 0. (W/(m K))
   * @return The biot value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double biot(double h, double l, double k) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_biot", "SDDDPP", h, l, k, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float biot(float h, float l, float k) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_biot_f32", "SFFFPP", h, l, k, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.
   *
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
   * @return The peclet value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double peclet(double v, double l, double alpha) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_peclet", "SDDDPP", v, l, alpha, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float peclet(float v, float l, float alpha) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_peclet_f32", "SFFFPP", v, l, alpha, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double stanton(double h, double rho, double v, double cp) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_stanton", "SDDDDPP", h, rho, v, cp, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float stanton(float h, float rho, float v, float cp) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_stanton_f32", "SFFFFPP", h, rho, v, cp, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.
   *
   * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
   * @param t elapsed time; finite, 0 or greater. (s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @return The fourier value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double fourier(double alpha, double t, double l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_fourier", "SDDDPP", alpha, t, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float fourier(float alpha, float t, float l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_fourier_f32", "SFFFPP", alpha, t, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.
   *
   * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
   * @param d mass diffusivity; finite, greater than 0. (m²/s)
   * @return The schmidt value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double schmidt(double nu, double d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_schmidt", "SDDPP", nu, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

  /**
   * Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.
   * This form uses single precision.
   *
   * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
   * @param d mass diffusivity; finite, greater than 0. (m²/s)
   * @return The schmidt value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static float schmidt(float nu, float d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_schmidt_f32", "SFFPP", nu, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.
   *
   * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @param d mass diffusivity; finite, greater than 0. (m²/s)
   * @return The sherwood value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double sherwood(double hm, double l, double d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_sherwood", "SDDDPP", hm, l, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float sherwood(float hm, float l, float d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_sherwood_f32", "SFFFPP", hm, l, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.
   *
   * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
   * @param d mass diffusivity; finite, greater than 0. (m²/s)
   * @return The lewis value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double lewis(double alpha, double d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_lewis", "SDDPP", alpha, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

  /**
   * Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.
   * This form uses single precision.
   *
   * @param alpha thermal diffusivity; finite, greater than 0. (m²/s)
   * @param d mass diffusivity; finite, greater than 0. (m²/s)
   * @return The lewis value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static float lewis(float alpha, float d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_lewis_f32", "SFFPP", alpha, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.
   *
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @param d mass diffusivity; finite, greater than 0. (m²/s)
   * @return The mass peclet value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double massPeclet(double v, double l, double d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_mass_peclet", "SDDDPP", v, l, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float massPeclet(float v, float l, float d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_mass_peclet_f32", "SFFFPP", v, l, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double grashof(double g, double beta, double dt, double l, double nu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_grashof", "SDDDDDPP", g, beta, dt, l, nu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float grashof(float g, float beta, float dt, float l, float nu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_grashof_f32", "SFFFFFPP", g, beta, dt, l, nu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double rayleigh(double g, double beta, double dt, double l, double nu, double alpha) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_rayleigh", "SDDDDDDPP", g, beta, dt, l, nu, alpha, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float rayleigh(float g, float beta, float dt, float l, float nu, float alpha) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_rayleigh_f32", "SFFFFFFPP", g, beta, dt, l, nu, alpha, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double richardson(double g, double beta, double dt, double l, double v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_richardson", "SDDDDDPP", g, beta, dt, l, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float richardson(float g, float beta, float dt, float l, float v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_richardson_f32", "SFFFFFPP", g, beta, dt, l, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.
   *
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
   * @param dt signed temperature difference; finite, any sign, but not 0. (K)
   * @return The eckert value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double eckert(double v, double cp, double dt) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_eckert", "SDDDPP", v, cp, dt, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float eckert(float v, float cp, float dt) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_eckert_f32", "SFFFPP", v, cp, dt, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double archimedes(double rho, double drho, double g, double l, double mu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_archimedes", "SDDDDDPP", rho, drho, g, l, mu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float archimedes(float rho, float drho, float g, float l, float mu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_archimedes_f32", "SFFFFFPP", rho, drho, g, l, mu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.
   *
   * @param g acceleration due to gravity; finite, greater than 0. (m/s²)
   * @param l characteristic length; finite, greater than 0. (m)
   * @param nu kinematic viscosity; finite, greater than 0. (m²/s)
   * @return The galilei value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double galilei(double g, double l, double nu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_galilei", "SDDDPP", g, l, nu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float galilei(float g, float l, float nu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_galilei_f32", "SFFFPP", g, l, nu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double morton(double g, double mu, double drho, double rho, double sigma) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_morton", "SDDDDDPP", g, mu, drho, rho, sigma, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float morton(float g, float mu, float drho, float rho, float sigma) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_morton_f32", "SFFFFFPP", g, mu, drho, rho, sigma, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double ohnesorge(double mu, double rho, double sigma, double l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_ohnesorge", "SDDDDPP", mu, rho, sigma, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float ohnesorge(float mu, float rho, float sigma, float l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_ohnesorge_f32", "SFFFFPP", mu, rho, sigma, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double dean(double rho, double v, double d, double mu, double dc) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_dean", "SDDDDDPP", rho, v, d, mu, dc, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float dean(float rho, float v, float d, float mu, float dc) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_dean_f32", "SFFFFFPP", rho, v, d, mu, dc, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.
   *
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param f Coriolis parameter, supplied directly; finite, greater than 0. (rad/s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @return The rossby value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double rossby(double v, double f, double l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_rossby", "SDDDPP", v, f, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float rossby(float v, float f, float l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_rossby_f32", "SFFFPP", v, f, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.
   *
   * @param nu kinematic viscosity; finite, 0 or greater. (m²/s)
   * @param f Coriolis parameter, supplied directly; finite, greater than 0. (rad/s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @return The ekman value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double ekman(double nu, double f, double l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_ekman", "SDDDPP", nu, f, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float ekman(float nu, float f, float l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_ekman_f32", "SFFFPP", nu, f, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.
   *
   * @param rho density; finite, greater than 0. (kg/m³)
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param kBulk bulk modulus; finite, greater than 0. (Pa)
   * @return The cauchy value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double cauchy(double rho, double v, double kBulk) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_cauchy", "SDDDPP", rho, v, kBulk, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float cauchy(float rho, float v, float kBulk) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_cauchy_f32", "SFFFPP", rho, v, kBulk, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.
   *
   * @param tau particle relaxation time; finite, 0 or greater. (s)
   * @param v flow speed; finite, 0 or greater. (m/s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @return The stokes number value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double stokesNumber(double tau, double v, double l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_stokes_number", "SDDDPP", tau, v, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float stokesNumber(float tau, float v, float l) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_stokes_number_f32", "SFFFPP", tau, v, l, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double hartmann(double b, double l, double sigmaE, double mu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_hartmann", "SDDDDPP", b, l, sigmaE, mu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float hartmann(float b, float l, float sigmaE, float mu) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_hartmann_f32", "SFFFFPP", b, l, sigmaE, mu, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.
   *
   * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
   * @param dt wall temperature minus saturation temperature; finite, any sign. (K)
   * @param hFg latent heat of vaporization; finite, greater than 0. (J/kg)
   * @return The jakob value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double jakob(double cp, double dt, double hFg) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_jakob", "SDDDPP", cp, dt, hFg, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float jakob(float cp, float dt, float hFg) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_jakob_f32", "SFFFPP", cp, dt, hFg, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.
   *
   * @param cp specific heat capacity; finite, greater than 0. (J/(kg K))
   * @param dt signed temperature difference; finite, any sign. (K)
   * @param lF latent heat of melting; finite, greater than 0. (J/kg)
   * @return The stefan value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double stefan(double cp, double dt, double lF) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_stefan", "SDDDPP", cp, dt, lF, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float stefan(float cp, float dt, float lF) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_stefan_f32", "SFFFPP", cp, dt, lF, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double graetz(double v, double d, double x, double alpha) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_graetz", "SDDDDPP", v, d, x, alpha, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float graetz(float v, float d, float x, float alpha) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_graetz_f32", "SFFFFPP", v, d, x, alpha, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.
   *
   * @param q heat flux at the surface; finite, 0 or greater. (W/m²)
   * @param massFlux mass flow per area; finite, greater than 0. (kg/(m² s))
   * @param hFg latent heat of vaporization; finite, greater than 0. (J/kg)
   * @return The boiling value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double boiling(double q, double massFlux, double hFg) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_boiling", "SDDDPP", q, massFlux, hFg, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float boiling(float q, float massFlux, float hFg) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_boiling_f32", "SFFFPP", q, massFlux, hFg, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.
   *
   * @param k first-order reaction rate constant; finite, 0 or greater. (1/s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @param v flow speed; finite, greater than 0. (m/s)
   * @return The damkohler value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double damkohler(double k, double l, double v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_damkohler", "SDDDPP", k, l, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float damkohler(float k, float l, float v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_damkohler_f32", "SFFFPP", k, l, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.
   *
   * @param l characteristic length; finite, 0 or greater. (m)
   * @param k first-order reaction rate constant; finite, 0 or greater. (1/s)
   * @param d effective diffusivity inside the material; finite, greater than 0. (m²/s)
   * @return The thiele modulus value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double thieleModulus(double l, double k, double d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_thiele_modulus", "SDDDPP", l, k, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float thieleModulus(float l, float k, float d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_thiele_modulus_f32", "SFFFPP", l, k, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.
   *
   * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
   * @param v flow speed; finite, greater than 0. (m/s)
   * @return The mass stanton value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double massStanton(double hm, double v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_mass_stanton", "SDDPP", hm, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

  /**
   * Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.
   * This form uses single precision.
   *
   * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
   * @param v flow speed; finite, greater than 0. (m/s)
   * @return The mass stanton value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static float massStanton(float hm, float v) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_mass_stanton_f32", "SFFPP", hm, v, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  /**
   * Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.
   *
   * @param hm mass transfer coefficient; finite, 0 or greater. (m/s)
   * @param l characteristic length; finite, greater than 0. (m)
   * @param d diffusivity inside the solid; finite, greater than 0. (m²/s)
   * @return The mass biot value (unit 1)
   * @throws DimensionalException when an input breaks its rule or the result overflows the float type
   */
  public static double massBiot(double hm, double l, double d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(8, 8);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_mass_biot", "SDDDPP", hm, l, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float massBiot(float hm, float l, float d) {
    try (Arena arena0 = Arena.ofConfined()) {
      MemorySegment slot0 = arena0.allocate(4, 4);
      MemorySegment detail0 = Native.detail(arena0);
      int status0 = Native.status("rm_dimensional_mass_biot_f32", "SFFFPP", hm, l, d, slot0, detail0);
      Native.check(status0, detail0);
      return slot0.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }


  // ---- matrix functions ----

  /**
   * Reduces the variables to echelon form.
   *
   * @param vars the dimension of each variable, 1 to 16 of them
   * @return the reduced matrix
   * @throws DimensionalException when an input breaks a rule
   */
  public static Echelon echelonForm(Dimension[] vars) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(1832, 8);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_echelon_form", "SPJPP", Native.dimensions(a, vars), (long) vars.length, out, d);
      Native.check(code, d);
      int rank = out.get(ValueLayout.JAVA_INT, 1820);
      int variables = out.get(ValueLayout.JAVA_INT, 1824);
      Rational[][] entries = new Rational[7][variables];
      for (int i = 0; i < 7; i++) {
        for (int j = 0; j < variables; j++) {
          entries[i][j] = Native.getRational(out, 16L * (i * 16 + j));
        }
      }
      int[] pivots = new int[rank];
      for (int i = 0; i < rank; i++) {
        pivots[i] = out.get(ValueLayout.JAVA_INT, 1792 + 4L * i);
      }
      return new Echelon(entries, pivots, rank, variables);
    }
  }

  /**
   * Counts the independent variables.
   *
   * @param vars the dimension of each variable, 1 to 16 of them
   * @return the rank
   * @throws DimensionalException when an input breaks a rule
   */
  public static int rank(Dimension[] vars) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(8, 8);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status("rm_dimensional_rank", "SPJPP", Native.dimensions(a, vars), (long) vars.length, out, d);
      Native.check(code, d);
      return size(out.get(ValueLayout.JAVA_LONG, 0));
    }
  }

  /**
   * Multiplies the variables, each raised to a whole power.
   *
   * @param vars the dimension of each variable
   * @param exponents one power for each variable
   * @return the dimension of the product
   * @throws DimensionalException when an input breaks a rule or an exponent overflows
   */
  public static Dimension productDimension(Dimension[] vars, long[] exponents) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(Native.DIMENSION_SIZE, 4);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_product_dimension",
              "SPJPJPP",
              Native.dimensions(a, vars),
              (long) vars.length,
              Native.longs(a, exponents),
              (long) exponents.length,
              out,
              d);
      Native.check(code, d);
      return Native.getDimension(out, 0);
    }
  }

  /**
   * Finds independent lists of powers whose products have no units.
   *
   * @param vars the dimension of each variable
   * @return one list of powers for each basis vector, each with one power for every variable
   * @throws DimensionalException when an input breaks a rule
   */
  public static long[][] nullspaceBasis(Dimension[] vars) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(16L * 16 * 8, 8);
      MemorySegment count = a.allocate(8, 8);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_nullspace_basis",
              "SPJPJPP",
              Native.dimensions(a, vars),
              (long) vars.length,
              out,
              16L,
              count,
              d);
      Native.check(code, d);
      int rows = size(count.get(ValueLayout.JAVA_LONG, 0));
      long[][] result = new long[rows][vars.length];
      for (int i = 0; i < rows; i++) {
        for (int j = 0; j < vars.length; j++) {
          result[i][j] = out.get(ValueLayout.JAVA_LONG, 8L * (i * 16 + j));
        }
      }
      return result;
    }
  }

  private static int[] readIndices(MemorySegment out, MemorySegment count) {
    int n = size(count.get(ValueLayout.JAVA_LONG, 0));
    int[] result = new int[n];
    for (int i = 0; i < n; i++) {
      result[i] = size(out.get(ValueLayout.JAVA_LONG, 8L * i));
    }
    return result;
  }

  /**
   * Chooses repeating variables in the order of the variables.
   *
   * @param vars the dimension of each variable
   * @return the positions of the chosen variables
   * @throws DimensionalException when an input breaks a rule
   */
  public static int[] defaultRepeating(Dimension[] vars) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(16L * 8, 8);
      MemorySegment count = a.allocate(8, 8);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_default_repeating",
              "SPJPJPP",
              Native.dimensions(a, vars),
              (long) vars.length,
              out,
              16L,
              count,
              d);
      Native.check(code, d);
      return readIndices(out, count);
    }
  }

  /**
   * Chooses repeating variables in an order that you prefer.
   *
   * @param vars the dimension of each variable
   * @param order the positions of the variables, most preferred first
   * @return the positions of the chosen variables
   * @throws DimensionalException when an input breaks a rule
   */
  public static int[] repeatingByPreference(Dimension[] vars, int[] order) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(16L * 8, 8);
      MemorySegment count = a.allocate(8, 8);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_repeating_by_preference",
              "SPJPJPJPP",
              Native.dimensions(a, vars),
              (long) vars.length,
              Native.sizes(a, order),
              (long) order.length,
              out,
              16L,
              count,
              d);
      Native.check(code, d);
      return readIndices(out, count);
    }
  }

  /**
   * Tells whether chosen variables can repeat in every pi group.
   *
   * @param vars the dimension of each variable
   * @param repeating the positions of the chosen variables
   * @return true when the chosen variables are independent and cancel the units of the others
   * @throws DimensionalException when an input breaks a rule
   */
  public static boolean isRepeatingSet(Dimension[] vars, int[] repeating) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(8, 8);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_is_repeating_set",
              "SPJPJPP",
              Native.dimensions(a, vars),
              (long) vars.length,
              Native.sizes(a, repeating),
              (long) repeating.length,
              out,
              d);
      Native.check(code, d);
      return out.get(ValueLayout.JAVA_LONG, 0) != 0;
    }
  }

  /**
   * Finds the pi groups for chosen repeating variables.
   *
   * @param vars the dimension of each variable
   * @param repeating the positions of the repeating variables
   * @return one group for each pi group, each with one power for every variable
   * @throws DimensionalException when an input breaks a rule
   */
  public static Rational[][] piGroups(Dimension[] vars, int[] repeating) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(16L * 16 * 16, 8);
      MemorySegment count = a.allocate(8, 8);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_pi_groups",
              "SPJPJPJPP",
              Native.dimensions(a, vars),
              (long) vars.length,
              Native.sizes(a, repeating),
              (long) repeating.length,
              out,
              16L,
              count,
              d);
      Native.check(code, d);
      int rows = size(count.get(ValueLayout.JAVA_LONG, 0));
      Rational[][] result = new Rational[rows][vars.length];
      for (int i = 0; i < rows; i++) {
        for (int j = 0; j < vars.length; j++) {
          result[i][j] = Native.getRational(out, 16L * (i * 16 + j));
        }
      }
      return result;
    }
  }

  /**
   * Computes the value of a pi group.
   *
   * @param group one power for every value
   * @param values the measured values
   * @return the value of the group
   * @throws DimensionalException when an input breaks a rule or the result overflows
   */
  public static double piValue(Rational[] group, double[] values) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(8, 8);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_pi_value",
              "SPJPJPP",
              Native.rationals(a, group),
              (long) group.length,
              Native.doubles(a, values),
              (long) values.length,
              out,
              d);
      Native.check(code, d);
      return out.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

  /**
   * Computes the value of a pi group in single precision.
   *
   * @param group one power for every value
   * @param values the measured values
   * @return the value of the group
   * @throws DimensionalException when an input breaks a rule or the result overflows
   */
  public static float piValue(Rational[] group, float[] values) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(4, 4);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_pi_value_f32",
              "SPJPJPP",
              Native.rationals(a, group),
              (long) group.length,
              Native.floats(a, values),
              (long) values.length,
              out,
              d);
      Native.check(code, d);
      return out.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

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
  public static double prototypeValue(
      Rational[] group, double[] model, double[] prototype, int unknown) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(8, 8);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_prototype_value",
              "SPJPJPJJPP",
              Native.rationals(a, group),
              (long) group.length,
              Native.doubles(a, model),
              (long) model.length,
              Native.doubles(a, prototype),
              (long) prototype.length,
              (long) unknown,
              out,
              d);
      Native.check(code, d);
      return out.get(ValueLayout.JAVA_DOUBLE, 0);
    }
  }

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
  public static float prototypeValue(
      Rational[] group, float[] model, float[] prototype, int unknown) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(4, 4);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status(
              "rm_dimensional_prototype_value_f32",
              "SPJPJPJJPP",
              Native.rationals(a, group),
              (long) group.length,
              Native.floats(a, model),
              (long) model.length,
              Native.floats(a, prototype),
              (long) prototype.length,
              (long) unknown,
              out,
              d);
      Native.check(code, d);
      return out.get(ValueLayout.JAVA_FLOAT, 0);
    }
  }

  // ---- dimension, rational, text and catalog ----

  private static Dimension dimensionOp(String name, Dimension x, Dimension y) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(Native.DIMENSION_SIZE, 4);
      MemorySegment d = Native.detail(a);
      MemorySegment sx = Native.dimensions(a, new Dimension[] {x});
      MemorySegment sy = Native.dimensions(a, new Dimension[] {y});
      Native.check(Native.status(name, "SPPPP", sx, sy, out, d), d);
      return Native.getDimension(out, 0);
    }
  }

  /**
   * Multiplies two dimensions.
   *
   * @param a the first dimension
   * @param b the second dimension
   * @return the dimension of the product
   * @throws DimensionalException when an exponent overflows
   */
  public static Dimension dimensionProduct(Dimension a, Dimension b) {
    return dimensionOp("rm_dimensional_dimension_product", a, b);
  }

  /**
   * Divides one dimension by another.
   *
   * @param a the dimension on top
   * @param b the dimension below
   * @return the dimension of the quotient
   * @throws DimensionalException when an exponent overflows
   */
  public static Dimension dimensionQuotient(Dimension a, Dimension b) {
    return dimensionOp("rm_dimensional_dimension_quotient", a, b);
  }

  /**
   * Raises a dimension to a whole power.
   *
   * @param a the dimension
   * @param k the power
   * @return the dimension of the power
   * @throws DimensionalException when an exponent overflows
   */
  public static Dimension dimensionPower(Dimension a, int k) {
    try (Arena arena = Arena.ofConfined()) {
      MemorySegment out = arena.allocate(Native.DIMENSION_SIZE, 4);
      MemorySegment d = Native.detail(arena);
      MemorySegment sa = Native.dimensions(arena, new Dimension[] {a});
      Native.check(Native.status("rm_dimensional_dimension_power", "SPIPP", sa, k, out, d), d);
      return Native.getDimension(out, 0);
    }
  }

  /**
   * Makes a fraction in lowest terms.
   *
   * @param num the numerator
   * @param den the denominator
   * @return the fraction
   * @throws DimensionalException when the denominator is 0 or the fraction does not fit
   */
  public static Rational rationalNew(long num, long den) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(Native.RATIONAL_SIZE, 8);
      MemorySegment d = Native.detail(a);
      Native.check(Native.status("rm_dimensional_rational_new", "SJJPP", num, den, out, d), d);
      return Native.getRational(out, 0);
    }
  }

  private static Rational rationalOp(String name, Rational x, Rational y) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(Native.RATIONAL_SIZE, 8);
      MemorySegment d = Native.detail(a);
      MemorySegment sx = Native.rationals(a, new Rational[] {x});
      MemorySegment sy = Native.rationals(a, new Rational[] {y});
      Native.check(Native.status(name, "SPPPP", sx, sy, out, d), d);
      return Native.getRational(out, 0);
    }
  }

  /**
   * Adds two fractions.
   *
   * @param a the first fraction
   * @param b the second fraction
   * @return the sum
   * @throws DimensionalException when the sum does not fit
   */
  public static Rational rationalCheckedAdd(Rational a, Rational b) {
    return rationalOp("rm_dimensional_rational_checked_add", a, b);
  }

  /**
   * Subtracts one fraction from another.
   *
   * @param a the first fraction
   * @param b the fraction to subtract
   * @return the difference
   * @throws DimensionalException when the difference does not fit
   */
  public static Rational rationalCheckedSub(Rational a, Rational b) {
    return rationalOp("rm_dimensional_rational_checked_sub", a, b);
  }

  /**
   * Multiplies two fractions.
   *
   * @param a the first fraction
   * @param b the second fraction
   * @return the product
   * @throws DimensionalException when the product does not fit
   */
  public static Rational rationalCheckedMul(Rational a, Rational b) {
    return rationalOp("rm_dimensional_rational_checked_mul", a, b);
  }

  /**
   * Divides one fraction by another.
   *
   * @param a the fraction on top
   * @param b the fraction below
   * @return the quotient
   * @throws DimensionalException when {@code b} is 0 or the quotient does not fit
   */
  public static Rational rationalCheckedDiv(Rational a, Rational b) {
    return rationalOp("rm_dimensional_rational_checked_div", a, b);
  }

  /**
   * Changes the sign of a fraction.
   *
   * @param a the fraction
   * @return the negative of the fraction
   * @throws DimensionalException when the result does not fit
   */
  public static Rational rationalCheckedNeg(Rational a) {
    try (Arena arena = Arena.ofConfined()) {
      MemorySegment out = arena.allocate(Native.RATIONAL_SIZE, 8);
      MemorySegment d = Native.detail(arena);
      MemorySegment sa = Native.rationals(arena, new Rational[] {a});
      Native.check(Native.status("rm_dimensional_rational_checked_neg", "SPPP", sa, out, d), d);
      return Native.getRational(out, 0);
    }
  }

  /**
   * Writes a dimension as text, such as {@code L M^-1}.
   *
   * @param dimension the dimension
   * @return the text
   * @throws DimensionalException when an input breaks a rule
   */
  public static String formatDimension(Dimension dimension) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment buf = a.allocate(128, 1);
      MemorySegment len = a.allocate(8, 8);
      MemorySegment d = Native.detail(a);
      MemorySegment sd = Native.dimensions(a, new Dimension[] {dimension});
      int code =
          Native.status("rm_dimensional_format_dimension", "SPPJPP", sd, buf, 99L, len, d);
      Native.check(code, d);
      return buf.getString(0, StandardCharsets.UTF_8);
    }
  }

  /**
   * Reads a dimension from text.
   *
   * @param text the text, such as {@code L M^-1}
   * @return the dimension
   * @throws DimensionalException when the text is not a dimension or an exponent overflows
   */
  public static Dimension parseDimension(String text) {
    byte[] bytes = text.getBytes(StandardCharsets.UTF_8);
    try (Arena a = Arena.ofConfined()) {
      MemorySegment in = a.allocate(Math.max(1, bytes.length), 1);
      MemorySegment.copy(bytes, 0, in, ValueLayout.JAVA_BYTE, 0, bytes.length);
      MemorySegment out = a.allocate(Native.DIMENSION_SIZE, 4);
      MemorySegment d = Native.detail(a);
      int code =
          Native.status("rm_dimensional_parse_dimension", "SPJPP", in, (long) bytes.length, out, d);
      Native.check(code, d);
      return Native.getDimension(out, 0);
    }
  }

  private static String text(MemorySegment s, long offset, int length) {
    return s.asSlice(offset, length).getString(0, StandardCharsets.UTF_8);
  }

  private static NamedNumber readNumber(MemorySegment s) {
    int count = s.get(ValueLayout.JAVA_INT, 92);
    java.util.List<Factor> factors = new java.util.ArrayList<>();
    for (int i = 0; i < count; i++) {
      long base = 96L + 40L * i;
      factors.add(
          new Factor(
              Native.getDimension(s, base), s.get(ValueLayout.JAVA_INT, base + 28), text(s, base + 32, 8)));
    }
    return new NamedNumber(
        text(s, 0, 8),
        text(s, 8, 32),
        text(s, 40, 16),
        text(s, 56, 32),
        s.get(ValueLayout.JAVA_INT, 88),
        factors);
  }

  /**
   * Looks up a named number by its symbol.
   *
   * @param symbol the symbol, such as {@code Re}
   * @return the entry of the catalog
   * @throws DimensionalException when the catalog has no such symbol
   */
  public static NamedNumber find(String symbol) {
    byte[] bytes = symbol.getBytes(StandardCharsets.UTF_8);
    try (Arena a = Arena.ofConfined()) {
      MemorySegment in = a.allocate(Math.max(1, bytes.length), 1);
      MemorySegment.copy(bytes, 0, in, ValueLayout.JAVA_BYTE, 0, bytes.length);
      MemorySegment out = a.allocate(336, 4);
      MemorySegment d = Native.detail(a);
      int code = Native.status("rm_dimensional_find", "SPJPP", in, (long) bytes.length, out, d);
      Native.check(code, d);
      return readNumber(out);
    }
  }

  /**
   * Reads one entry of the catalog.
   *
   * @param index the position, from 0 to {@code catalogLen() - 1}
   * @return the entry
   * @throws DimensionalException when the position is out of range
   */
  public static NamedNumber catalog(int index) {
    try (Arena a = Arena.ofConfined()) {
      MemorySegment out = a.allocate(336, 4);
      MemorySegment d = Native.detail(a);
      int code = Native.status("rm_dimensional_catalog", "SJPP", (long) index, out, d);
      Native.check(code, d);
      return readNumber(out);
    }
  }

  /**
   * Counts the entries of the catalog.
   *
   * @return the count
   */
  public static int catalogLen() {
    return size((long) Native.value("rm_dimensional_catalog_len", "Z"));
  }

  /**
   * Gives the version of the C library.
   *
   * @return the version text
   */
  @SuppressWarnings("restricted")
  public static String version() {
    MemorySegment p = (MemorySegment) Native.value("rm_dimensional_version", "P");
    return p.reinterpret(64).getString(0, StandardCharsets.UTF_8);
  }

  // ---- generated uncertainty overloads: begin ----
  /**
   * Propagates the uncertainty of the inputs of {@link #reynolds} through it.
   * The inputs are independent. Inputs are in the order of the plain call: rho, v, l, mu.
   *
   * @param rho the measured input
   * @param v the measured input
   * @param l the measured input
   * @param mu the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult reynolds(Measured rho, Measured v, Measured l, Measured mu) {
    return reynoldsPropagate(
        Uncertain.values(rho, v, l, mu), Uncertain.stdDevs(rho, v, l, mu), null);
  }

  /**
   * Propagates uncertainty through {@link #reynolds} with arrays and a correlation matrix.
   *
   * @param value the 4 values in plain order
   * @param stdDev the 4 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult reynoldsPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_reynolds_propagate", 4, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #reynoldsKinematic} through it.
   * The inputs are independent. Inputs are in the order of the plain call: v, l, nu.
   *
   * @param v the measured input
   * @param l the measured input
   * @param nu the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult reynoldsKinematic(Measured v, Measured l, Measured nu) {
    return reynoldsKinematicPropagate(
        Uncertain.values(v, l, nu), Uncertain.stdDevs(v, l, nu), null);
  }

  /**
   * Propagates uncertainty through {@link #reynoldsKinematic} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult reynoldsKinematicPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_reynolds_kinematic_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #mach} through it.
   * The inputs are independent. Inputs are in the order of the plain call: v, c.
   *
   * @param v the measured input
   * @param c the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult mach(Measured v, Measured c) {
    return machPropagate(
        Uncertain.values(v, c), Uncertain.stdDevs(v, c), null);
  }

  /**
   * Propagates uncertainty through {@link #mach} with arrays and a correlation matrix.
   *
   * @param value the 2 values in plain order
   * @param stdDev the 2 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult machPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_mach_propagate", 2, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #froude} through it.
   * The inputs are independent. Inputs are in the order of the plain call: v, g, l.
   *
   * @param v the measured input
   * @param g the measured input
   * @param l the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult froude(Measured v, Measured g, Measured l) {
    return froudePropagate(
        Uncertain.values(v, g, l), Uncertain.stdDevs(v, g, l), null);
  }

  /**
   * Propagates uncertainty through {@link #froude} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult froudePropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_froude_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #euler} through it.
   * The inputs are independent. Inputs are in the order of the plain call: dp, rho, v.
   *
   * @param dp the measured input
   * @param rho the measured input
   * @param v the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult euler(Measured dp, Measured rho, Measured v) {
    return eulerPropagate(
        Uncertain.values(dp, rho, v), Uncertain.stdDevs(dp, rho, v), null);
  }

  /**
   * Propagates uncertainty through {@link #euler} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult eulerPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_euler_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #strouhal} through it.
   * The inputs are independent. Inputs are in the order of the plain call: f, l, v.
   *
   * @param f the measured input
   * @param l the measured input
   * @param v the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult strouhal(Measured f, Measured l, Measured v) {
    return strouhalPropagate(
        Uncertain.values(f, l, v), Uncertain.stdDevs(f, l, v), null);
  }

  /**
   * Propagates uncertainty through {@link #strouhal} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult strouhalPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_strouhal_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #knudsen} through it.
   * The inputs are independent. Inputs are in the order of the plain call: lambda, l.
   *
   * @param lambda the measured input
   * @param l the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult knudsen(Measured lambda, Measured l) {
    return knudsenPropagate(
        Uncertain.values(lambda, l), Uncertain.stdDevs(lambda, l), null);
  }

  /**
   * Propagates uncertainty through {@link #knudsen} with arrays and a correlation matrix.
   *
   * @param value the 2 values in plain order
   * @param stdDev the 2 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult knudsenPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_knudsen_propagate", 2, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #weber} through it.
   * The inputs are independent. Inputs are in the order of the plain call: rho, v, l, sigma.
   *
   * @param rho the measured input
   * @param v the measured input
   * @param l the measured input
   * @param sigma the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult weber(Measured rho, Measured v, Measured l, Measured sigma) {
    return weberPropagate(
        Uncertain.values(rho, v, l, sigma), Uncertain.stdDevs(rho, v, l, sigma), null);
  }

  /**
   * Propagates uncertainty through {@link #weber} with arrays and a correlation matrix.
   *
   * @param value the 4 values in plain order
   * @param stdDev the 4 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult weberPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_weber_propagate", 4, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #capillary} through it.
   * The inputs are independent. Inputs are in the order of the plain call: mu, v, sigma.
   *
   * @param mu the measured input
   * @param v the measured input
   * @param sigma the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult capillary(Measured mu, Measured v, Measured sigma) {
    return capillaryPropagate(
        Uncertain.values(mu, v, sigma), Uncertain.stdDevs(mu, v, sigma), null);
  }

  /**
   * Propagates uncertainty through {@link #capillary} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult capillaryPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_capillary_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #bond} through it.
   * The inputs are independent. Inputs are in the order of the plain call: drho, g, l, sigma.
   *
   * @param drho the measured input
   * @param g the measured input
   * @param l the measured input
   * @param sigma the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult bond(Measured drho, Measured g, Measured l, Measured sigma) {
    return bondPropagate(
        Uncertain.values(drho, g, l, sigma), Uncertain.stdDevs(drho, g, l, sigma), null);
  }

  /**
   * Propagates uncertainty through {@link #bond} with arrays and a correlation matrix.
   *
   * @param value the 4 values in plain order
   * @param stdDev the 4 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult bondPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_bond_propagate", 4, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #prandtl} through it.
   * The inputs are independent. Inputs are in the order of the plain call: cp, mu, k.
   *
   * @param cp the measured input
   * @param mu the measured input
   * @param k the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult prandtl(Measured cp, Measured mu, Measured k) {
    return prandtlPropagate(
        Uncertain.values(cp, mu, k), Uncertain.stdDevs(cp, mu, k), null);
  }

  /**
   * Propagates uncertainty through {@link #prandtl} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult prandtlPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_prandtl_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #nusselt} through it.
   * The inputs are independent. Inputs are in the order of the plain call: h, l, k.
   *
   * @param h the measured input
   * @param l the measured input
   * @param k the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult nusselt(Measured h, Measured l, Measured k) {
    return nusseltPropagate(
        Uncertain.values(h, l, k), Uncertain.stdDevs(h, l, k), null);
  }

  /**
   * Propagates uncertainty through {@link #nusselt} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult nusseltPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_nusselt_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #biot} through it.
   * The inputs are independent. Inputs are in the order of the plain call: h, l, k.
   *
   * @param h the measured input
   * @param l the measured input
   * @param k the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult biot(Measured h, Measured l, Measured k) {
    return biotPropagate(
        Uncertain.values(h, l, k), Uncertain.stdDevs(h, l, k), null);
  }

  /**
   * Propagates uncertainty through {@link #biot} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult biotPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_biot_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #peclet} through it.
   * The inputs are independent. Inputs are in the order of the plain call: v, l, alpha.
   *
   * @param v the measured input
   * @param l the measured input
   * @param alpha the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult peclet(Measured v, Measured l, Measured alpha) {
    return pecletPropagate(
        Uncertain.values(v, l, alpha), Uncertain.stdDevs(v, l, alpha), null);
  }

  /**
   * Propagates uncertainty through {@link #peclet} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult pecletPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_peclet_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #stanton} through it.
   * The inputs are independent. Inputs are in the order of the plain call: h, rho, v, cp.
   *
   * @param h the measured input
   * @param rho the measured input
   * @param v the measured input
   * @param cp the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult stanton(Measured h, Measured rho, Measured v, Measured cp) {
    return stantonPropagate(
        Uncertain.values(h, rho, v, cp), Uncertain.stdDevs(h, rho, v, cp), null);
  }

  /**
   * Propagates uncertainty through {@link #stanton} with arrays and a correlation matrix.
   *
   * @param value the 4 values in plain order
   * @param stdDev the 4 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult stantonPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_stanton_propagate", 4, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #fourier} through it.
   * The inputs are independent. Inputs are in the order of the plain call: alpha, t, l.
   *
   * @param alpha the measured input
   * @param t the measured input
   * @param l the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult fourier(Measured alpha, Measured t, Measured l) {
    return fourierPropagate(
        Uncertain.values(alpha, t, l), Uncertain.stdDevs(alpha, t, l), null);
  }

  /**
   * Propagates uncertainty through {@link #fourier} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult fourierPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_fourier_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #schmidt} through it.
   * The inputs are independent. Inputs are in the order of the plain call: nu, d.
   *
   * @param nu the measured input
   * @param d the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult schmidt(Measured nu, Measured d) {
    return schmidtPropagate(
        Uncertain.values(nu, d), Uncertain.stdDevs(nu, d), null);
  }

  /**
   * Propagates uncertainty through {@link #schmidt} with arrays and a correlation matrix.
   *
   * @param value the 2 values in plain order
   * @param stdDev the 2 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult schmidtPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_schmidt_propagate", 2, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #sherwood} through it.
   * The inputs are independent. Inputs are in the order of the plain call: hm, l, d.
   *
   * @param hm the measured input
   * @param l the measured input
   * @param d the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult sherwood(Measured hm, Measured l, Measured d) {
    return sherwoodPropagate(
        Uncertain.values(hm, l, d), Uncertain.stdDevs(hm, l, d), null);
  }

  /**
   * Propagates uncertainty through {@link #sherwood} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult sherwoodPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_sherwood_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #lewis} through it.
   * The inputs are independent. Inputs are in the order of the plain call: alpha, d.
   *
   * @param alpha the measured input
   * @param d the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult lewis(Measured alpha, Measured d) {
    return lewisPropagate(
        Uncertain.values(alpha, d), Uncertain.stdDevs(alpha, d), null);
  }

  /**
   * Propagates uncertainty through {@link #lewis} with arrays and a correlation matrix.
   *
   * @param value the 2 values in plain order
   * @param stdDev the 2 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult lewisPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_lewis_propagate", 2, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #massPeclet} through it.
   * The inputs are independent. Inputs are in the order of the plain call: v, l, d.
   *
   * @param v the measured input
   * @param l the measured input
   * @param d the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult massPeclet(Measured v, Measured l, Measured d) {
    return massPecletPropagate(
        Uncertain.values(v, l, d), Uncertain.stdDevs(v, l, d), null);
  }

  /**
   * Propagates uncertainty through {@link #massPeclet} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult massPecletPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_mass_peclet_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #grashof} through it.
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
  public static UncertainResult grashof(Measured g, Measured beta, Measured dt, Measured l, Measured nu) {
    return grashofPropagate(
        Uncertain.values(g, beta, dt, l, nu), Uncertain.stdDevs(g, beta, dt, l, nu), null);
  }

  /**
   * Propagates uncertainty through {@link #grashof} with arrays and a correlation matrix.
   *
   * @param value the 5 values in plain order
   * @param stdDev the 5 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult grashofPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_grashof_propagate", 5, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #rayleigh} through it.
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
  public static UncertainResult rayleigh(Measured g, Measured beta, Measured dt, Measured l, Measured nu, Measured alpha) {
    return rayleighPropagate(
        Uncertain.values(g, beta, dt, l, nu, alpha), Uncertain.stdDevs(g, beta, dt, l, nu, alpha), null);
  }

  /**
   * Propagates uncertainty through {@link #rayleigh} with arrays and a correlation matrix.
   *
   * @param value the 6 values in plain order
   * @param stdDev the 6 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 6 by 6 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult rayleighPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_rayleigh_propagate", 6, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #richardson} through it.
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
  public static UncertainResult richardson(Measured g, Measured beta, Measured dt, Measured l, Measured v) {
    return richardsonPropagate(
        Uncertain.values(g, beta, dt, l, v), Uncertain.stdDevs(g, beta, dt, l, v), null);
  }

  /**
   * Propagates uncertainty through {@link #richardson} with arrays and a correlation matrix.
   *
   * @param value the 5 values in plain order
   * @param stdDev the 5 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult richardsonPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_richardson_propagate", 5, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #eckert} through it.
   * The inputs are independent. Inputs are in the order of the plain call: v, cp, dt.
   *
   * @param v the measured input
   * @param cp the measured input
   * @param dt the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult eckert(Measured v, Measured cp, Measured dt) {
    return eckertPropagate(
        Uncertain.values(v, cp, dt), Uncertain.stdDevs(v, cp, dt), null);
  }

  /**
   * Propagates uncertainty through {@link #eckert} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult eckertPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_eckert_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #archimedes} through it.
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
  public static UncertainResult archimedes(Measured rho, Measured drho, Measured g, Measured l, Measured mu) {
    return archimedesPropagate(
        Uncertain.values(rho, drho, g, l, mu), Uncertain.stdDevs(rho, drho, g, l, mu), null);
  }

  /**
   * Propagates uncertainty through {@link #archimedes} with arrays and a correlation matrix.
   *
   * @param value the 5 values in plain order
   * @param stdDev the 5 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult archimedesPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_archimedes_propagate", 5, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #galilei} through it.
   * The inputs are independent. Inputs are in the order of the plain call: g, l, nu.
   *
   * @param g the measured input
   * @param l the measured input
   * @param nu the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult galilei(Measured g, Measured l, Measured nu) {
    return galileiPropagate(
        Uncertain.values(g, l, nu), Uncertain.stdDevs(g, l, nu), null);
  }

  /**
   * Propagates uncertainty through {@link #galilei} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult galileiPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_galilei_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #morton} through it.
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
  public static UncertainResult morton(Measured g, Measured mu, Measured drho, Measured rho, Measured sigma) {
    return mortonPropagate(
        Uncertain.values(g, mu, drho, rho, sigma), Uncertain.stdDevs(g, mu, drho, rho, sigma), null);
  }

  /**
   * Propagates uncertainty through {@link #morton} with arrays and a correlation matrix.
   *
   * @param value the 5 values in plain order
   * @param stdDev the 5 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult mortonPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_morton_propagate", 5, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #ohnesorge} through it.
   * The inputs are independent. Inputs are in the order of the plain call: mu, rho, sigma, l.
   *
   * @param mu the measured input
   * @param rho the measured input
   * @param sigma the measured input
   * @param l the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult ohnesorge(Measured mu, Measured rho, Measured sigma, Measured l) {
    return ohnesorgePropagate(
        Uncertain.values(mu, rho, sigma, l), Uncertain.stdDevs(mu, rho, sigma, l), null);
  }

  /**
   * Propagates uncertainty through {@link #ohnesorge} with arrays and a correlation matrix.
   *
   * @param value the 4 values in plain order
   * @param stdDev the 4 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult ohnesorgePropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_ohnesorge_propagate", 4, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #dean} through it.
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
  public static UncertainResult dean(Measured rho, Measured v, Measured d, Measured mu, Measured dc) {
    return deanPropagate(
        Uncertain.values(rho, v, d, mu, dc), Uncertain.stdDevs(rho, v, d, mu, dc), null);
  }

  /**
   * Propagates uncertainty through {@link #dean} with arrays and a correlation matrix.
   *
   * @param value the 5 values in plain order
   * @param stdDev the 5 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 5 by 5 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult deanPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_dean_propagate", 5, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #rossby} through it.
   * The inputs are independent. Inputs are in the order of the plain call: v, f, l.
   *
   * @param v the measured input
   * @param f the measured input
   * @param l the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult rossby(Measured v, Measured f, Measured l) {
    return rossbyPropagate(
        Uncertain.values(v, f, l), Uncertain.stdDevs(v, f, l), null);
  }

  /**
   * Propagates uncertainty through {@link #rossby} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult rossbyPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_rossby_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #ekman} through it.
   * The inputs are independent. Inputs are in the order of the plain call: nu, f, l.
   *
   * @param nu the measured input
   * @param f the measured input
   * @param l the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult ekman(Measured nu, Measured f, Measured l) {
    return ekmanPropagate(
        Uncertain.values(nu, f, l), Uncertain.stdDevs(nu, f, l), null);
  }

  /**
   * Propagates uncertainty through {@link #ekman} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult ekmanPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_ekman_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #cauchy} through it.
   * The inputs are independent. Inputs are in the order of the plain call: rho, v, kBulk.
   *
   * @param rho the measured input
   * @param v the measured input
   * @param kBulk the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult cauchy(Measured rho, Measured v, Measured kBulk) {
    return cauchyPropagate(
        Uncertain.values(rho, v, kBulk), Uncertain.stdDevs(rho, v, kBulk), null);
  }

  /**
   * Propagates uncertainty through {@link #cauchy} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult cauchyPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_cauchy_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #stokesNumber} through it.
   * The inputs are independent. Inputs are in the order of the plain call: tau, v, l.
   *
   * @param tau the measured input
   * @param v the measured input
   * @param l the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult stokesNumber(Measured tau, Measured v, Measured l) {
    return stokesNumberPropagate(
        Uncertain.values(tau, v, l), Uncertain.stdDevs(tau, v, l), null);
  }

  /**
   * Propagates uncertainty through {@link #stokesNumber} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult stokesNumberPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_stokes_number_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #hartmann} through it.
   * The inputs are independent. Inputs are in the order of the plain call: b, l, sigmaE, mu.
   *
   * @param b the measured input
   * @param l the measured input
   * @param sigmaE the measured input
   * @param mu the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult hartmann(Measured b, Measured l, Measured sigmaE, Measured mu) {
    return hartmannPropagate(
        Uncertain.values(b, l, sigmaE, mu), Uncertain.stdDevs(b, l, sigmaE, mu), null);
  }

  /**
   * Propagates uncertainty through {@link #hartmann} with arrays and a correlation matrix.
   *
   * @param value the 4 values in plain order
   * @param stdDev the 4 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult hartmannPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_hartmann_propagate", 4, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #jakob} through it.
   * The inputs are independent. Inputs are in the order of the plain call: cp, dt, hFg.
   *
   * @param cp the measured input
   * @param dt the measured input
   * @param hFg the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult jakob(Measured cp, Measured dt, Measured hFg) {
    return jakobPropagate(
        Uncertain.values(cp, dt, hFg), Uncertain.stdDevs(cp, dt, hFg), null);
  }

  /**
   * Propagates uncertainty through {@link #jakob} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult jakobPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_jakob_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #stefan} through it.
   * The inputs are independent. Inputs are in the order of the plain call: cp, dt, lF.
   *
   * @param cp the measured input
   * @param dt the measured input
   * @param lF the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult stefan(Measured cp, Measured dt, Measured lF) {
    return stefanPropagate(
        Uncertain.values(cp, dt, lF), Uncertain.stdDevs(cp, dt, lF), null);
  }

  /**
   * Propagates uncertainty through {@link #stefan} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult stefanPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_stefan_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #graetz} through it.
   * The inputs are independent. Inputs are in the order of the plain call: v, d, x, alpha.
   *
   * @param v the measured input
   * @param d the measured input
   * @param x the measured input
   * @param alpha the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult graetz(Measured v, Measured d, Measured x, Measured alpha) {
    return graetzPropagate(
        Uncertain.values(v, d, x, alpha), Uncertain.stdDevs(v, d, x, alpha), null);
  }

  /**
   * Propagates uncertainty through {@link #graetz} with arrays and a correlation matrix.
   *
   * @param value the 4 values in plain order
   * @param stdDev the 4 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 4 by 4 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult graetzPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_graetz_propagate", 4, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #boiling} through it.
   * The inputs are independent. Inputs are in the order of the plain call: q, massFlux, hFg.
   *
   * @param q the measured input
   * @param massFlux the measured input
   * @param hFg the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult boiling(Measured q, Measured massFlux, Measured hFg) {
    return boilingPropagate(
        Uncertain.values(q, massFlux, hFg), Uncertain.stdDevs(q, massFlux, hFg), null);
  }

  /**
   * Propagates uncertainty through {@link #boiling} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult boilingPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_boiling_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #damkohler} through it.
   * The inputs are independent. Inputs are in the order of the plain call: k, l, v.
   *
   * @param k the measured input
   * @param l the measured input
   * @param v the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult damkohler(Measured k, Measured l, Measured v) {
    return damkohlerPropagate(
        Uncertain.values(k, l, v), Uncertain.stdDevs(k, l, v), null);
  }

  /**
   * Propagates uncertainty through {@link #damkohler} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult damkohlerPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_damkohler_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #thieleModulus} through it.
   * The inputs are independent. Inputs are in the order of the plain call: l, k, d.
   *
   * @param l the measured input
   * @param k the measured input
   * @param d the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult thieleModulus(Measured l, Measured k, Measured d) {
    return thieleModulusPropagate(
        Uncertain.values(l, k, d), Uncertain.stdDevs(l, k, d), null);
  }

  /**
   * Propagates uncertainty through {@link #thieleModulus} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult thieleModulusPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_thiele_modulus_propagate", 3, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #massStanton} through it.
   * The inputs are independent. Inputs are in the order of the plain call: hm, v.
   *
   * @param hm the measured input
   * @param v the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult massStanton(Measured hm, Measured v) {
    return massStantonPropagate(
        Uncertain.values(hm, v), Uncertain.stdDevs(hm, v), null);
  }

  /**
   * Propagates uncertainty through {@link #massStanton} with arrays and a correlation matrix.
   *
   * @param value the 2 values in plain order
   * @param stdDev the 2 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 2 by 2 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult massStantonPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_mass_stanton_propagate", 2, value, stdDev, corr);
  }

  /**
   * Propagates the uncertainty of the inputs of {@link #massBiot} through it.
   * The inputs are independent. Inputs are in the order of the plain call: hm, l, d.
   *
   * @param hm the measured input
   * @param l the measured input
   * @param d the measured input
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult massBiot(Measured hm, Measured l, Measured d) {
    return massBiotPropagate(
        Uncertain.values(hm, l, d), Uncertain.stdDevs(hm, l, d), null);
  }

  /**
   * Propagates uncertainty through {@link #massBiot} with arrays and a correlation matrix.
   *
   * @param value the 3 values in plain order
   * @param stdDev the 3 standard deviations in plain order
   * @param corr null for independent inputs, else a symmetric 3 by 3 correlation matrix
   * @return the value, the standard deviation, the gradient and the notes
   * @throws DimensionalException when an input breaks its rule or the C library rejects the call
   */
  public static UncertainResult massBiotPropagate(
      double[] value, double[] stdDev, double[][] corr) {
    return Uncertain.propagate("rm_dimensional_mass_biot_propagate", 3, value, stdDev, corr);
  }

  // ---- generated uncertainty overloads: end ----
}
