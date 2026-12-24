package com.ricemath.dimensional;

/**
 * A measured input: a value and its standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation; finite and not negative, 0 for an exact input
 */
public record Measured(double value, double stdDev) {
  /** Checks the standard deviation. */
  public Measured {
    if (Double.isNaN(stdDev) || Double.isInfinite(stdDev) || stdDev < 0.0) {
      throw DimensionalException.of(
          DimensionalException.Kind.BAD_STD_DEV,
          "std_dev",
          "the standard deviation must be finite and not negative");
    }
  }

  /**
   * Returns an input without uncertainty.
   *
   * @param x the value
   * @return the input with standard deviation 0
   */
  public static Measured exact(double x) {
    return new Measured(x, 0.0);
  }
}
