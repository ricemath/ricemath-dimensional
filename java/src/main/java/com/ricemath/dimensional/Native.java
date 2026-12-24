package com.ricemath.dimensional;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.concurrent.ConcurrentHashMap;

/** Calls into the C library and decodes its error detail. Each call has its own confined arena. */
final class Native {
  static final int DETAIL_SIZE = 208;
  static final int DIMENSION_SIZE = 28;
  static final int RATIONAL_SIZE = 16;
  static final int MAX_VARIABLES = 16;

  private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

  private Native() {}

  private static MemoryLayout layout(char c) {
    return switch (c) {
      case 'D' -> ValueLayout.JAVA_DOUBLE;
      case 'F' -> ValueLayout.JAVA_FLOAT;
      case 'I' -> ValueLayout.JAVA_INT;
      case 'J', 'L', 'Z' -> ValueLayout.JAVA_LONG;
      case 'P' -> ValueLayout.ADDRESS;
      default -> throw new IllegalArgumentException("signature letter " + c);
    };
  }

  /**
   * Returns the handle of a C function. The first letter of the signature is the result (V for a
   * status code of type int, Z for size_t, P for a pointer); the other letters are the arguments.
   */
  @SuppressWarnings("restricted")
  private static MethodHandle handle(String name, String signature) {
    return HANDLES.computeIfAbsent(
        name,
        key -> {
          MemoryLayout[] args = new MemoryLayout[signature.length() - 1];
          for (int i = 1; i < signature.length(); i++) {
            args[i - 1] = layout(signature.charAt(i));
          }
          char result = signature.charAt(0);
          FunctionDescriptor descriptor =
              result == 'V'
                  ? FunctionDescriptor.ofVoid(args)
                  : FunctionDescriptor.of(layout(result == 'S' ? 'I' : result), args);
          MemorySegment address =
              Library.lookup()
                  .find(key)
                  .orElseThrow(() -> new UnsatisfiedLinkError("The C library has no symbol " + key));
          return Linker.nativeLinker().downcallHandle(address, descriptor);
        });
  }

  /** Calls a C function that returns a status code; the signature starts with S. */
  static int status(String name, String signature, Object... args) {
    return (int) invoke(handle(name, signature), args);
  }

  /** Calls a C function with another result type. */
  static Object value(String name, String signature, Object... args) {
    return invoke(handle(name, signature), args);
  }

  private static Object invoke(MethodHandle h, Object[] args) {
    try {
      return h.invokeWithArguments(args);
    } catch (RuntimeException | Error e) {
      throw e;
    } catch (Throwable t) {
      throw new IllegalStateException(t);
    }
  }

  static MemorySegment detail(Arena arena) {
    return arena.allocate(DETAIL_SIZE, 8);
  }

  /** Throws the Java exception for a code other than 0. */
  static void check(int code, MemorySegment detail) {
    if (code == 0) {
      return;
    }
    int number = code & 0xFF;
    DimensionalException.Kind kind =
        switch (number) {
          case 1 -> DimensionalException.Kind.INVALID_INPUT;
          case 2 -> DimensionalException.Kind.NO_VALUE;
          case 3 -> DimensionalException.Kind.NULL_POINTER;
          case 4 -> DimensionalException.Kind.PANIC;
          case 6 -> DimensionalException.Kind.BAD_STD_DEV;
          case 7 -> DimensionalException.Kind.BAD_CORRELATION;
          case 8 -> DimensionalException.Kind.UNAVAILABLE;
          default -> DimensionalException.Kind.UNKNOWN_ERROR;
        };
    int parameter = (code >>> 8) - 1;
    throw new DimensionalException(
        kind,
        parameter,
        detail.asSlice(48, 32).getString(0),
        detail.asSlice(80, 128).getString(0),
        detail.get(ValueLayout.JAVA_INT, 4),
        detail.get(ValueLayout.JAVA_LONG, 8),
        detail.get(ValueLayout.JAVA_LONG, 16),
        detail.get(ValueLayout.JAVA_LONG, 24),
        detail.get(ValueLayout.JAVA_DOUBLE, 32),
        detail.get(ValueLayout.JAVA_DOUBLE, 40));
  }

  static MemorySegment dimensions(Arena arena, Dimension[] values) {
    MemorySegment s = arena.allocate(Math.max(1, values.length * DIMENSION_SIZE), 4);
    for (int i = 0; i < values.length; i++) {
      putDimension(s, (long) i * DIMENSION_SIZE, values[i]);
    }
    return s;
  }

  static void putDimension(MemorySegment s, long offset, Dimension d) {
    for (int k = 0; k < 7; k++) {
      s.set(ValueLayout.JAVA_INT, offset + 4L * k, d.exponents()[k]);
    }
  }

  static Dimension getDimension(MemorySegment s, long offset) {
    int[] e = new int[7];
    for (int k = 0; k < 7; k++) {
      e[k] = s.get(ValueLayout.JAVA_INT, offset + 4L * k);
    }
    return new Dimension(e);
  }

  static void putRational(MemorySegment s, long offset, Rational r) {
    s.set(ValueLayout.JAVA_LONG, offset, r.num());
    s.set(ValueLayout.JAVA_LONG, offset + 8, r.den());
  }

  static Rational getRational(MemorySegment s, long offset) {
    return new Rational(
        s.get(ValueLayout.JAVA_LONG, offset), s.get(ValueLayout.JAVA_LONG, offset + 8));
  }

  static MemorySegment rationals(Arena arena, Rational[] values) {
    MemorySegment s = arena.allocate(Math.max(1, values.length * RATIONAL_SIZE), 8);
    for (int i = 0; i < values.length; i++) {
      putRational(s, (long) i * RATIONAL_SIZE, values[i]);
    }
    return s;
  }

  static MemorySegment longs(Arena arena, long[] values) {
    MemorySegment s = arena.allocate(Math.max(1, values.length * 8), 8);
    for (int i = 0; i < values.length; i++) {
      s.set(ValueLayout.JAVA_LONG, 8L * i, values[i]);
    }
    return s;
  }

  static MemorySegment sizes(Arena arena, int[] values) {
    long[] wide = new long[values.length];
    for (int i = 0; i < values.length; i++) {
      wide[i] = values[i];
    }
    return longs(arena, wide);
  }

  static MemorySegment doubles(Arena arena, double[] values) {
    MemorySegment s = arena.allocate(Math.max(1, values.length * 8), 8);
    for (int i = 0; i < values.length; i++) {
      s.set(ValueLayout.JAVA_DOUBLE, 8L * i, values[i]);
    }
    return s;
  }

  static MemorySegment floats(Arena arena, float[] values) {
    MemorySegment s = arena.allocate(Math.max(1, values.length * 4), 4);
    for (int i = 0; i < values.length; i++) {
      s.set(ValueLayout.JAVA_FLOAT, 4L * i, values[i]);
    }
    return s;
  }
}
