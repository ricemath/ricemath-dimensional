package com.ricemath.dimensional;

/** Given input that the C library rejects, when a method is called, then an exception names the error. */
public final class ErrorTest {
  private ErrorTest() {}

  /**
   * Runs the checks.
   *
   * @param args not used
   */
  public static void main(String[] args) {
    DimensionalException e = null;
    try {
      Dimensional.reynolds(-1.0, 1.5, 0.05, 0.001002);
    } catch (DimensionalException caught) {
      e = caught;
    }
    Check.that(e != null, "reynolds with a negative density must throw");
    Check.equal(DimensionalException.Kind.INVALID_INPUT, e.kind(), "kind");
    Check.equal("rho", e.field(), "field");
    Check.that(e.parameter() == 0, "parameter position");
    Check.that(!e.reason().isEmpty(), "reason");
    Check.that(e.getMessage().contains("rho"), "message names the field");

    try {
      Dimensional.reynolds(Double.NaN, 1.5, 0.05, 0.001002);
      Check.that(false, "NaN must throw");
    } catch (DimensionalException caught) {
      Check.equal(DimensionalException.Kind.INVALID_INPUT, caught.kind(), "NaN kind");
    }
    try {
      Dimensional.reynolds(Double.MAX_VALUE, Double.MAX_VALUE, Double.MAX_VALUE, Double.MIN_NORMAL);
      Check.that(false, "overflow must throw");
    } catch (DimensionalException caught) {
      Check.equal(DimensionalException.Kind.NO_VALUE, caught.kind(), "overflow kind");
    }
    try {
      Dimensional.rank(new Dimension[0]);
      Check.that(false, "empty variables must throw");
    } catch (DimensionalException caught) {
      Check.equal("vars", caught.field(), "empty variables field");
    }
    try {
      Dimensional.rationalNew(1, 0);
      Check.that(false, "zero denominator must throw");
    } catch (DimensionalException caught) {
      Check.equal(DimensionalException.Kind.INVALID_INPUT, caught.kind(), "zero denominator");
    }
    try {
      Dimensional.parseDimension("not a dimension ^^");
      Check.that(false, "bad text must throw");
    } catch (DimensionalException caught) {
      Check.equal("text", caught.field(), "bad text field");
    }
    Check.equal(Dimension.of(1, 0, 0, 0, 0, 0, 0), Dimensional.parseDimension("M"), "process goes on");
    String missing = Library.missingMessage(Library.platform("Plan9", "mips"));
    Check.that(missing.contains("plan9-mips"), "the error names the platform");
    Check.that(missing.contains(Library.PROPERTY), "the error names the property");
    Check.equal("macos-aarch64", Library.platform("Mac OS X", "aarch64"), "macos name");
    Check.equal("windows-x86_64", Library.platform("Windows 11", "amd64"), "windows name");
    Check.equal("linux-x86_64", Library.platform("Linux", "x86_64"), "linux name");
    System.out.println("ErrorTest: all checks passed");
  }
}
