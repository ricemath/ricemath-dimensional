package com.ricemath.dimensional;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;

/** Calls the propagation functions of the C library and maps the note to the Java types. */
final class Uncertain {
  private static final System.Logger LOGGER = System.getLogger("com.ricemath.dimensional");
  private static final int NOTE_NEAR_LIMIT = 1;
  private static final int NOTE_UNAVAILABLE = 2;

  private Uncertain() {}

  static double[] values(Measured... inputs) {
    double[] out = new double[inputs.length];
    for (int i = 0; i < inputs.length; i++) {
      out[i] = inputs[i].value();
    }
    return out;
  }

  static double[] stdDevs(Measured... inputs) {
    double[] out = new double[inputs.length];
    for (int i = 0; i < inputs.length; i++) {
      out[i] = inputs[i].stdDev();
    }
    return out;
  }

  private static DimensionalException shape(
      DimensionalException.Kind kind, String field, String reason) {
    return DimensionalException.of(kind, field, reason);
  }

  /**
   * Calls one C propagation function.
   *
   * @param symbol the C function
   * @param n the number of inputs of the plain function
   * @param value the values in plain order
   * @param stdDev the standard deviations in plain order
   * @param corr null for independent inputs, else an n by n correlation matrix
   * @return the result
   */
  static UncertainResult propagate(
      String symbol, int n, double[] value, double[] stdDev, double[][] corr) {
    if (value == null || value.length != n) {
      throw shape(DimensionalException.Kind.INVALID_INPUT, "value", "expected " + n + " values");
    }
    if (stdDev == null || stdDev.length != n) {
      throw shape(
          DimensionalException.Kind.BAD_STD_DEV, "std_dev", "expected " + n + " standard deviations");
    }
    if (corr != null) {
      if (corr.length != n) {
        throw shape(DimensionalException.Kind.BAD_CORRELATION, "corr", "expected " + n + " rows");
      }
      for (double[] row : corr) {
        if (row == null || row.length != n) {
          throw shape(
              DimensionalException.Kind.BAD_CORRELATION, "corr", "each row needs " + n + " entries");
        }
      }
    }
    try (Arena arena = Arena.ofConfined()) {
      MemorySegment values = Native.doubles(arena, value);
      MemorySegment devs = Native.doubles(arena, stdDev);
      MemorySegment matrix = MemorySegment.NULL;
      if (corr != null) {
        double[] flat = new double[n * n];
        for (int i = 0; i < n; i++) {
          System.arraycopy(corr[i], 0, flat, i * n, n);
        }
        matrix = Native.doubles(arena, flat);
      }
      MemorySegment outValue = arena.allocate(8, 8);
      MemorySegment outStd = arena.allocate(8, 8);
      MemorySegment outNote = arena.allocate(4, 4);
      MemorySegment grad = arena.allocate(Math.max(8, 8L * n), 8);
      MemorySegment detail = Native.detail(arena);
      int status =
          Native.status(
              symbol, "SPPPPPPPP", values, devs, matrix, outValue, outStd, outNote, grad, detail);
      Native.check(status, detail);
      double plain = outValue.get(ValueLayout.JAVA_DOUBLE, 0);
      int note = outNote.get(ValueLayout.JAVA_INT, 0);
      int kind = note % 256;
      int input = note / 256 - 1;
      List<Warning> warnings = new ArrayList<>();
      if (kind == NOTE_NEAR_LIMIT) {
        warnings.add(new Warning(Warning.Kind.NEAR_LIMIT, input));
        LOGGER.log(
            System.Logger.Level.WARNING,
            "{0}: the two-standard-deviation interval of input {1} reaches a domain boundary",
            symbol,
            input);
      } else if (kind == NOTE_UNAVAILABLE) {
        warnings.add(new Warning(Warning.Kind.UNAVAILABLE, input));
        return UncertainResult.unavailable(plain, "no linear uncertainty exists", warnings);
      }
      double[] gradient = new double[n];
      for (int i = 0; i < n; i++) {
        gradient[i] = grad.get(ValueLayout.JAVA_DOUBLE, 8L * i);
      }
      return UncertainResult.available(
          plain, outStd.get(ValueLayout.JAVA_DOUBLE, 0), gradient, warnings);
    }
  }
}
