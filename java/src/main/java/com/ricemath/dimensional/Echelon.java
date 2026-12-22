package com.ricemath.dimensional;

import java.util.Arrays;

/**
 * A reduced matrix that shows which variables are independent.
 *
 * @param entries seven rows, each with one fraction for every variable
 * @param pivots the column of the leading entry of each independent row
 * @param rank the count of independent variables
 * @param variables the count of variables
 */
public record Echelon(Rational[][] entries, int[] pivots, int rank, int variables) {
  @Override
  public boolean equals(Object other) {
    return other instanceof Echelon e
        && Arrays.deepEquals(entries, e.entries)
        && Arrays.equals(pivots, e.pivots)
        && rank == e.rank
        && variables == e.variables;
  }

  @Override
  public int hashCode() {
    return 31 * Arrays.deepHashCode(entries) + Arrays.hashCode(pivots) + rank + variables;
  }

  @Override
  public String toString() {
    return "Echelon[rank=" + rank + ", variables=" + variables + ", pivots=" + Arrays.toString(pivots) + "]";
  }
}
