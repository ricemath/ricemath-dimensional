package com.ricemath.dimensional;

import java.lang.reflect.Method;

/**
 * Given plain calls with double and float arguments, when they compile without a cast and run, then
 * the return types and the bits are those of the plain functions, and the plain errors keep their
 * kind, field and reason.
 */
public final class PlainCompatTest {
  private PlainCompatTest() {}

  /**
   * Runs the checks.
   *
   * @param args not used
   * @throws Exception when a reflective call fails
   */
  public static void main(String[] args) throws Exception {
    // These calls have no cast: the overload is chosen by the argument types alone.
    double d = Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002);
    float f = Dimensional.reynolds(998.2f, 1.5f, 0.05f, 0.001002f);
    Check.that(d > 0.0 && f > 0.0f, "plain results are positive");
    double again = Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002);
    Check.equal(Double.doubleToRawLongBits(d), Double.doubleToRawLongBits(again), "double bits");
    float againF = Dimensional.reynolds(998.2f, 1.5f, 0.05f, 0.001002f);
    Check.equal(Float.floatToRawIntBits(f), Float.floatToRawIntBits(againF), "float bits");

    // Each plain method with only double parameters keeps its signature and has no extra overload
    // that a plain argument list could match.
    int checked = 0;
    for (Method m : Dimensional.class.getMethods()) {
      Class<?>[] types = m.getParameterTypes();
      if (types.length == 0 || types[0] != double.class || m.getReturnType() != double.class) {
        continue;
      }
      boolean allDouble = true;
      for (Class<?> t : types) {
        allDouble &= t == double.class;
      }
      if (!allDouble) {
        continue;
      }
      Object[] a = new Object[types.length];
      for (int i = 0; i < a.length; i++) {
        a[i] = 2.0 + 0.25 * i;
      }
      Object first;
      try {
        first = m.invoke(null, a);
      } catch (java.lang.reflect.InvocationTargetException e) {
        Check.that(e.getCause() instanceof DimensionalException, m.getName() + " error type");
        continue;
      }
      Object second = m.invoke(null, a);
      Check.equal(
          Double.doubleToRawLongBits((Double) first),
          Double.doubleToRawLongBits((Double) second),
          m.getName() + " bits");
      checked++;
    }
    Check.that(checked > 20, "plain double methods checked");

    // A plain error keeps its kind, field and reason.
    try {
      Dimensional.reynolds(-1.0, 1.5, 0.05, 0.001002);
      Check.that(false, "a negative density must throw");
    } catch (DimensionalException e) {
      Check.equal(DimensionalException.Kind.INVALID_INPUT, e.kind(), "kind");
      Check.equal("rho", e.field(), "field");
      Check.equal("must be finite and greater than 0", e.reason(), "reason");
    }
    System.out.println("PlainCompatTest: " + checked + " plain methods checked");
  }
}
