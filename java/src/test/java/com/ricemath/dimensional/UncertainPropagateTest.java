package com.ricemath.dimensional;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Given each propagate function of the C header, when the Java overload and the Propagate method
 * are called, then the plain value keeps its bits, the standard deviation follows the gradient, and
 * errors, notes and the log follow the rules.
 */
public final class UncertainPropagateTest {
  private UncertainPropagateTest() {}

  private static String camel(String snake) {
    String[] parts = snake.split("_");
    StringBuilder b = new StringBuilder(parts[0]);
    for (int i = 1; i < parts.length; i++) {
      b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
    }
    return b.toString();
  }

  private static Method find(String name, Class<?> first, int count) {
    for (Method m : Dimensional.class.getMethods()) {
      Class<?>[] types = m.getParameterTypes();
      if (m.getName().equals(name) && types.length == count && types[0] == first) {
        return m;
      }
    }
    throw new AssertionError("no method " + name);
  }

  private static Object call(Method m, Object... args) throws Exception {
    return m.invoke(null, args);
  }

  /**
   * Runs the checks.
   *
   * @param args the path of the uncertainty header; optional
   * @throws Exception when a file cannot be read or a call fails
   */
  public static void main(String[] args) throws Exception {
    String header =
        Files.readString(
            Path.of(args.length > 0 ? args[0] : "capi/include/ricemath_dimensional_uncertain.h"));
    Matcher m =
        Pattern.compile(
                "^int32_t rm_dimensional_([a-z0-9_]+)_propagate\\(", Pattern.MULTILINE)
            .matcher(header);
    List<String> names = new ArrayList<>();
    while (m.find()) {
      names.add(m.group(1));
    }
    Check.equal(42, names.size(), "count of propagate functions");
    for (String bare : names) {
      String name = camel(bare);
      Method plainMethod = null;
      for (Method c : Dimensional.class.getMethods()) {
        if (c.getName().equals(name)
            && c.getReturnType() == double.class
            && c.getParameterTypes()[0] == double.class) {
          plainMethod = c;
        }
      }
      Check.that(plainMethod != null, "plain method " + name);
      int n = plainMethod.getParameterCount();
      Object[] plainArgs = new Object[n];
      Measured[] measured = new Measured[n];
      double[] value = new double[n];
      double[] sd = new double[n];
      for (int i = 0; i < n; i++) {
        value[i] = 2.0 + 0.25 * i;
        sd[i] = 0.01 * (i + 1);
        plainArgs[i] = value[i];
        measured[i] = new Measured(value[i], sd[i]);
      }
      double plain = (double) call(plainMethod, plainArgs);
      Method overload = find(name, Measured.class, n);
      Check.equal(UncertainResult.class, overload.getReturnType(), name + " return type");
      UncertainResult r = (UncertainResult) call(overload, (Object[]) measured);
      Check.equal(
          Double.doubleToRawLongBits(plain),
          Double.doubleToRawLongBits(r.value()),
          name + " plain bits");
      double[] g = r.gradient();
      Check.equal(n, g.length, name + " gradient length");
      double sum = 0.0;
      for (int i = 0; i < n; i++) {
        sum += g[i] * sd[i] * g[i] * sd[i];
      }
      Check.that(
          Math.abs(Math.sqrt(sum) - r.stdDev()) <= 1e-12 * Math.max(1.0, r.stdDev()),
          name + " std_dev follows the gradient");
      UncertainResult p =
          (UncertainResult) call(find(name + "Propagate", double[].class, 3), value, sd, null);
      Check.equal(r.stdDev(), p.stdDev(), name + " Propagate std_dev");
      double[][] id = new double[n][n];
      for (int i = 0; i < n; i++) {
        id[i][i] = 1.0;
      }
      UncertainResult q =
          (UncertainResult) call(find(name + "Propagate", double[].class, 3), value, sd, id);
      Check.that(
          Math.abs(q.stdDev() - r.stdDev()) <= 1e-12 * Math.max(1.0, r.stdDev()),
          name + " identity matrix equals independent");
      // A bad standard deviation, a bad matrix and a wrong length each give their own error.
      double[] badSd = sd.clone();
      badSd[0] = -1.0;
      expect(DimensionalException.Kind.BAD_STD_DEV, name, value, badSd, null);
      double[][] skew = new double[n][n];
      for (int i = 0; i < n; i++) {
        skew[i][i] = 2.0;
      }
      expect(DimensionalException.Kind.BAD_CORRELATION, name, value, sd, skew);
      expect(DimensionalException.Kind.BAD_CORRELATION, name, value, sd, new double[n + 1][n + 1]);
      expect(DimensionalException.Kind.INVALID_INPUT, name, new double[n + 1], sd, null);
    }

    // A reynolds input that sits next to its boundary gives one near_limit note.
    UncertainResult near =
        Dimensional.reynolds(
            Measured.exact(1.0), new Measured(0.01, 0.01), Measured.exact(1.0), Measured.exact(1.0));
    Check.equal(1, near.warnings().size(), "one near_limit warning");
    Check.equal(Warning.Kind.NEAR_LIMIT, near.warnings().get(0).kind(), "near_limit kind");
    Check.equal(1, near.warnings().get(0).input(), "near_limit input");

    // A plain error keeps its plain kind.
    try {
      Dimensional.reynolds(
          Measured.exact(-1.0), Measured.exact(1.0), Measured.exact(1.0), Measured.exact(1.0));
      Check.that(false, "a negative density must throw");
    } catch (DimensionalException e) {
      Check.equal(DimensionalException.Kind.INVALID_INPUT, e.kind(), "plain error kind");
    }
    System.out.println("UncertainPropagateTest: " + names.size() + " functions checked");
  }

  private static void expect(
      DimensionalException.Kind kind, String name, double[] v, double[] s, double[][] c)
      throws Exception {
    Method method = find(name + "Propagate", double[].class, 3);
    try {
      method.invoke(null, v, s, c);
    } catch (java.lang.reflect.InvocationTargetException e) {
      Check.equal(kind, ((DimensionalException) e.getCause()).kind(), name + " error kind");
      return;
    }
    throw new AssertionError(name + " must throw " + kind);
  }
}
