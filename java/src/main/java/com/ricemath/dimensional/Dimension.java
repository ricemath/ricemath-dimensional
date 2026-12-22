package com.ricemath.dimensional;

import java.util.Arrays;

/**
 * A kind of measurement as seven whole exponents, in the order mass, length, time, current,
 * temperature, amount and light.
 *
 * @param exponents the seven exponents; the array is copied
 */
public record Dimension(int[] exponents) {
  /** Checks the length and copies the array. */
  public Dimension {
    if (exponents.length != 7) {
      throw new IllegalArgumentException("a dimension has 7 exponents, not " + exponents.length);
    }
    exponents = exponents.clone();
  }

  /**
   * Makes a dimension from its seven exponents.
   *
   * @param exponents the exponents
   * @return the dimension
   */
  public static Dimension of(int... exponents) {
    return new Dimension(exponents);
  }

  /**
   * Returns a copy of the seven exponents.
   *
   * @return the exponents
   */
  @Override
  public int[] exponents() {
    return exponents.clone();
  }

  @Override
  public boolean equals(Object other) {
    return other instanceof Dimension d && Arrays.equals(exponents, d.exponents);
  }

  @Override
  public int hashCode() {
    return Arrays.hashCode(exponents);
  }

  @Override
  public String toString() {
    return Arrays.toString(exponents);
  }
}
