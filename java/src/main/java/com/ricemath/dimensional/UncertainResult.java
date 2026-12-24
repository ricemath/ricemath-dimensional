package com.ricemath.dimensional;

import java.util.List;

/**
 * The result of a propagation: a value, its standard deviation, the gradient and the warnings.
 *
 * <p>An unavailable result has no usable standard deviation or gradient; reading them throws.
 */
public final class UncertainResult {
  private final double value;
  private final double stdDev;
  private final double[] gradient;
  private final List<Warning> warnings;
  private final String reason;
  private final boolean available;

  private UncertainResult(
      double value,
      double stdDev,
      double[] gradient,
      List<Warning> warnings,
      boolean available,
      String reason) {
    this.value = value;
    this.stdDev = stdDev;
    this.gradient = gradient;
    this.warnings = warnings;
    this.available = available;
    this.reason = reason;
  }

  /**
   * Makes an available result.
   *
   * @param value the plain result
   * @param stdDev the standard deviation of the result
   * @param gradient the partial derivatives in input order
   * @param warnings the notes
   * @return the result
   */
  public static UncertainResult available(
      double value, double stdDev, double[] gradient, List<Warning> warnings) {
    return new UncertainResult(
        value, stdDev, gradient.clone(), List.copyOf(warnings), true, "");
  }

  /**
   * Makes a result whose uncertainty is not available.
   *
   * @param value the plain result
   * @param reason the reason in plain words
   * @param warnings the notes
   * @return the result
   */
  public static UncertainResult unavailable(double value, String reason, List<Warning> warnings) {
    return new UncertainResult(
        value, Double.NaN, new double[0], List.copyOf(warnings), false, reason);
  }

  /**
   * Tells whether the standard deviation and gradient can be read.
   *
   * @return true when available
   */
  public boolean isAvailable() {
    return available;
  }

  /**
   * Returns the plain result.
   *
   * @return the value
   */
  public double value() {
    return value;
  }

  /**
   * Returns the standard deviation.
   *
   * @return the standard deviation
   * @throws DimensionalException of kind UNAVAILABLE when the output is not available
   */
  public double stdDev() {
    requireAvailable();
    return stdDev;
  }

  /**
   * Returns a copy of the gradient.
   *
   * @return the partial derivatives in input order
   * @throws DimensionalException of kind UNAVAILABLE when the output is not available
   */
  public double[] gradient() {
    requireAvailable();
    return gradient.clone();
  }

  /**
   * Returns the notes.
   *
   * @return an unmodifiable list
   */
  public List<Warning> warnings() {
    return warnings;
  }

  private void requireAvailable() {
    if (!available) {
      throw DimensionalException.of(DimensionalException.Kind.UNAVAILABLE, "std_dev", reason);
    }
  }

  @Override
  public String toString() {
    if (!available) {
      return "UncertainResult[value=" + value + ", unavailable: " + reason + ", warnings=" + warnings + "]";
    }
    return "UncertainResult[value="
        + value
        + ", stdDev="
        + stdDev
        + ", gradient="
        + java.util.Arrays.toString(gradient)
        + ", warnings="
        + warnings
        + "]";
  }
}
