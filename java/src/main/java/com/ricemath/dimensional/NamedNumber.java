package com.ricemath.dimensional;

import java.util.List;

/**
 * An entry of the catalog of named dimensionless numbers.
 *
 * @param symbol the short symbol, such as Re
 * @param name the name, such as Reynolds number
 * @param function the name of the function that computes it
 * @param definition the formula in words
 * @param denominator the power that divides all exponents of the definition
 * @param factors the measurements of the definition
 */
public record NamedNumber(
    String symbol,
    String name,
    String function,
    String definition,
    int denominator,
    List<Factor> factors) {
  /** Copies the list of factors. */
  public NamedNumber {
    factors = List.copyOf(factors);
  }
}
