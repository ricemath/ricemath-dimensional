package com.ricemath.dimensional;

import java.util.List;

/** Given the shared uncertainty types, when they are built and read, then they follow the rules. */
public final class UncertainTypesTest {
  private UncertainTypesTest() {}

  private static DimensionalException.Kind kindOf(double sd) {
    try {
      new Measured(1.0, sd);
    } catch (DimensionalException e) {
      Check.equal("std_dev", e.field(), "field");
      return e.kind();
    }
    return null;
  }

  /**
   * Runs the checks.
   *
   * @param args not used
   */
  public static void main(String[] args) {
    Measured m = new Measured(2.5, 0.5);
    Check.equal(2.5, m.value(), "value");
    Check.equal(0.5, m.stdDev(), "stdDev");
    Check.equal(0.0, Measured.exact(3.0).stdDev(), "exact stdDev");
    Check.equal(3.0, Measured.exact(3.0).value(), "exact value");
    for (double sd :
        new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, Double.NaN}) {
      Check.equal(DimensionalException.Kind.BAD_STD_DEV, kindOf(sd), "bad std_dev " + sd);
    }

    UncertainResult r =
        UncertainResult.available(
            10.0, 0.2, new double[] {1.0, 2.0}, List.of(new Warning(Warning.Kind.NEAR_LIMIT, 1)));
    Check.that(r.isAvailable(), "available");
    Check.equal(10.0, r.value(), "result value");
    Check.equal(0.2, r.stdDev(), "result stdDev");
    Check.equal(2.0, r.gradient()[1], "gradient");
    Check.equal(1, r.warnings().get(0).input(), "warning input");
    Check.that(r.toString().contains("near_limit at input 1"), "toString has warning");

    UncertainResult u =
        UncertainResult.unavailable(4.0, "slope undefined", List.of());
    Check.that(!u.isAvailable(), "unavailable");
    Check.equal(4.0, u.value(), "plain value stays readable");
    try {
      u.stdDev();
      Check.that(false, "read must throw");
    } catch (DimensionalException e) {
      Check.equal(DimensionalException.Kind.UNAVAILABLE, e.kind(), "unavailable kind");
      Check.equal("slope undefined", e.reason(), "reason");
    }
    try {
      u.gradient();
      Check.that(false, "gradient read must throw");
    } catch (DimensionalException e) {
      Check.equal(DimensionalException.Kind.UNAVAILABLE, e.kind(), "gradient kind");
    }
  }
}
