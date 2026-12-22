package com.ricemath.dimensional;

/**
 * An exact fraction.
 *
 * @param num the numerator
 * @param den the denominator
 */
public record Rational(long num, long den) {
  @Override
  public String toString() {
    return den == 1 ? Long.toString(num) : num + "/" + den;
  }
}
