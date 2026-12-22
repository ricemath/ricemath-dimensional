package com.ricemath.dimensional;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/**
 * Given the repository's test files, when the replay runs, then each result agrees with the file at
 * the tolerance of the other bindings.
 */
public final class ReplayTest {
  private static final List<String> FAILURES = new ArrayList<>();
  private static int rows;
  private static int skipped;

  private ReplayTest() {}

  private static String camel(String snake) {
    String[] parts = snake.split("_");
    StringBuilder b = new StringBuilder(parts[0]);
    for (int i = 1; i < parts.length; i++) {
      b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
    }
    return b.toString();
  }

  private static void fail(String file, String function, String args, String why) {
    if (FAILURES.size() < 20) {
      FAILURES.add(file + " " + function + "(" + args + "): " + why);
    }
  }

  private static double number(String text) {
    return switch (text.toLowerCase(java.util.Locale.ROOT)) {
      case "nan" -> Double.NaN;
      case "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY;
      case "-inf", "-infinity" -> Double.NEGATIVE_INFINITY;
      default -> Double.parseDouble(text);
    };
  }

  private static long[] longs(String[] parts, int from, int to) {
    long[] r = new long[to - from];
    for (int i = from; i < to; i++) {
      r[i - from] = Long.parseLong(parts[i]);
    }
    return r;
  }

  private static Dimension[] variables(String[] p, int n) {
    Dimension[] v = new Dimension[n];
    for (int i = 0; i < n; i++) {
      int[] e = new int[7];
      for (int k = 0; k < 7; k++) {
        e[k] = Integer.parseInt(p[1 + 7 * i + k]);
      }
      v[i] = new Dimension(e);
    }
    return v;
  }

  private static String join(long[] values) {
    StringBuilder b = new StringBuilder();
    for (long v : values) {
      b.append(b.length() == 0 ? "" : ",").append(v);
    }
    return b.toString();
  }

  private static void floats(Path dir, String file, boolean single) throws Exception {
    for (String line : Files.readAllLines(dir.resolve(file))) {
      if (line.startsWith("#") || line.startsWith("function\t")) {
        continue;
      }
      String[] c = line.split("\t", -1);
      String function = c[0];
      String[] a = c[1].split(",");
      String error = c[2];
      Class<?> type = single ? float.class : double.class;
      Class<?>[] types = new Class<?>[a.length];
      Object[] values = new Object[a.length];
      for (int i = 0; i < a.length; i++) {
        types[i] = type;
        values[i] = single ? (Object) (float) number(a[i]) : (Object) number(a[i]);
      }
      Method m = Dimensional.class.getMethod(camel(function), types);
      rows++;
      try {
        Object got = m.invoke(null, values);
        if (!error.equals("-")) {
          fail(file, function, c[1], "expected error " + error);
          continue;
        }
        double y = ((Number) got).doubleValue();
        double o = Double.parseDouble(c[3]);
        double scale = Double.parseDouble(c[4]);
        double k = Double.parseDouble(c[5]);
        double eps = single ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        double tiny = single ? Float.MIN_NORMAL : Double.MIN_NORMAL;
        if (!(Math.abs(y - o) <= k * (eps * scale + tiny))) {
          fail(file, function, c[1], "value " + y + " differs from " + o);
        }
      } catch (InvocationTargetException e) {
        if (!(e.getCause() instanceof DimensionalException x)) {
          throw e;
        }
        String got =
            x.kind() == DimensionalException.Kind.NO_VALUE
                ? "NoValue"
                : "InvalidInput:" + x.field();
        if (!got.equals(error)) {
          fail(file, function, c[1], "error " + got + " but the file has " + error);
        }
      }
    }
  }

  private static String run(String function, String text) {
    String[] p = text.split(",", -1);
    switch (function) {
      case "rank":
        return Integer.toString(Dimensional.rank(variables(p, Integer.parseInt(p[0]))));
      case "product_dimension": {
        int n = Integer.parseInt(p[0]);
        return Dimensional.productDimension(variables(p, n), longs(p, 1 + 7 * n, p.length)) .toString()
            .replace("[", "").replace("]", "").replace(" ", "");
      }
      case "nullspace_basis": {
        int n = Integer.parseInt(p[0]);
        long[][] rows = Dimensional.nullspaceBasis(variables(p, n));
        StringBuilder b = new StringBuilder(Integer.toString(rows.length));
        for (long[] r : rows) {
          b.append(',').append(join(r));
        }
        return b.toString();
      }
      case "default_repeating": {
        int n = Integer.parseInt(p[0]);
        int[] r = Dimensional.defaultRepeating(variables(p, n));
        StringBuilder b = new StringBuilder(Integer.toString(r.length));
        for (int v : r) {
          b.append(',').append(v);
        }
        return b.toString();
      }
      case "pi_groups": {
        int n = Integer.parseInt(p[0]);
        int count = Integer.parseInt(p[1 + 7 * n]);
        int[] repeating = new int[count];
        for (int i = 0; i < count; i++) {
          repeating[i] = Integer.parseInt(p[2 + 7 * n + i]);
        }
        Rational[][] g = Dimensional.piGroups(variables(p, n), repeating);
        StringBuilder b = new StringBuilder(Integer.toString(g.length));
        for (Rational[] row : g) {
          for (Rational r : row) {
            b.append(',').append(r);
          }
        }
        return b.toString();
      }
      case "format_dimension": {
        int[] e = new int[7];
        for (int k = 0; k < 7; k++) {
          e[k] = Integer.parseInt(p[k]);
        }
        return Dimensional.formatDimension(new Dimension(e));
      }
      case "parse_dimension":
        return Dimensional.parseDimension(text).toString().replace("[", "").replace("]", "").replace(" ", "");
      case "find":
        return Dimensional.find(text).function();
      case "catalog": {
        NamedNumber n = Dimensional.catalog(Integer.parseInt(text));
        StringBuilder f = new StringBuilder();
        for (Factor x : n.factors()) {
          f.append(f.length() == 0 ? "" : ";").append(x.name()).append(':').append(x.exponent()).append(':')
              .append(x.dimension().toString().replace("[", "").replace("]", "").replace(" ", ""));
        }
        return n.symbol() + "|" + n.name() + "|" + n.function() + "|" + n.definition() + "|" + n.denominator() + "|" + f;
      }
      default:
        throw new IllegalStateException("unknown function " + function);
    }
  }

  private static void exact(Path dir) throws Exception {
    for (String line : Files.readAllLines(dir.resolve("exact.tsv"))) {
      if (line.startsWith("#") || line.startsWith("function\t")) {
        continue;
      }
      String[] c = line.split("\t", -1);
      String function = c[0];
      String error = c[2];
      if (error.equals("InvalidInput:out") || error.equals("InvalidInput:buf")) {
        // The binding sizes the output itself, so a caller cannot give a short buffer.
        skipped++;
        continue;
      }
      rows++;
      try {
        String got = run(function, c[1]);
        if (!error.equals("-")) {
          fail("exact.tsv", function, c[1], "expected error " + error);
        } else if (!got.equals(c[3])) {
          fail("exact.tsv", function, c[1], "got " + got + " but the file has " + c[3]);
        }
      } catch (DimensionalException x) {
        String got =
            x.kind() == DimensionalException.Kind.NO_VALUE
                ? "NoValue"
                : "InvalidInput:" + x.field();
        if (!got.equals(error)) {
          fail("exact.tsv", function, c[1], "error " + got + " but the file has " + error);
        }
      }
    }
  }

  /**
   * Runs the replay.
   *
   * @param args the folder of the test files; it is optional
   * @throws Exception when a file cannot be read
   */
  public static void main(String[] args) throws Exception {
    Path dir = Path.of(args.length > 0 ? args[0] : "tests/fixtures");
    floats(dir, "values.tsv", false);
    floats(dir, "values_f32.tsv", true);
    exact(dir);
    if (!FAILURES.isEmpty()) {
      throw new AssertionError(String.join("\n", FAILURES));
    }
    Check.that(rows > 1000, "too few rows replayed: " + rows);
    System.out.println("ReplayTest: " + rows + " rows agree, " + skipped + " buffer-size rows skipped");
  }
}
