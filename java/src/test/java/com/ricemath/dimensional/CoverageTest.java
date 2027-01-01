package com.ricemath.dimensional;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Given each function of the C header, when this test runs, then the function has a Java method or a
 * named reason in java/README.md.
 */
public final class CoverageTest {
  private static final Map<String, String> EXCEPTIONS =
      Map.of(
          "rm_dimensional_error_kind", "status codes",
          "rm_dimensional_error_kind_name", "status codes",
          "rm_dimensional_reynolds_batch", "the batch calls of this language come with its own task",
          "rm_dimensional_mach_batch", "the batch calls of this language come with its own task",
          "rm_dimensional_prandtl_batch", "the batch calls of this language come with its own task",
          "rm_dimensional_nusselt_batch", "the batch calls of this language come with its own task");

  private CoverageTest() {}

  private static String camel(String snake) {
    String[] parts = snake.split("_");
    StringBuilder b = new StringBuilder(parts[0]);
    for (int i = 1; i < parts.length; i++) {
      b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
    }
    return b.toString();
  }

  /**
   * Runs the checks.
   *
   * @param args the path of the header and the path of the page; both are optional
   * @throws Exception when a file cannot be read
   */
  public static void main(String[] args) throws Exception {
    String header = Files.readString(Path.of(args.length > 0 ? args[0] : "capi/include/ricemath_dimensional.h"));
    String page = Files.readString(Path.of(args.length > 1 ? args[1] : "java/README.md"));
    Matcher m = Pattern.compile("^(?:int32_t |size_t |const char \\*)(rm_dimensional_[a-z0-9_]+)\\(", Pattern.MULTILINE).matcher(header);
    List<String> names = new ArrayList<>();
    while (m.find()) {
      names.add(m.group(1));
    }
    Check.equal(199, names.size(), "count of functions in the header");
    int covered = 0;
    for (String name : names) {
      String bare = name.substring("rm_dimensional_".length());
      // The forms of this language come with its own task.
      if ((bare.endsWith("_ratio") || bare.endsWith("_i64"))
          && names.contains(name.substring(0, name.lastIndexOf('_')))) {
        continue;
      }
      if (EXCEPTIONS.containsKey(name)) {
        Check.that(page.contains("`" + name + "`"), name + " has no reason in java/README.md");
        continue;
      }
      boolean single = bare.endsWith("_f32");
      String method = camel(single ? bare.substring(0, bare.length() - 4) : bare);
      boolean found = false;
      for (Method candidate : Dimensional.class.getMethods()) {
        if (!candidate.getName().equals(method)) {
          continue;
        }
        boolean hasFloat = false;
        for (Class<?> type : candidate.getParameterTypes()) {
          hasFloat |= type == float.class || type == float[].class;
        }
        found |= !single || hasFloat;
      }
      Check.that(found, name + " has neither a Java method " + method + " nor an exception entry");
      covered++;
    }
    for (String name : EXCEPTIONS.keySet()) {
      Check.that(names.contains(name), "the exception list names a function that is not in the header: " + name);
    }
    System.out.println("CoverageTest: " + covered + " functions have a Java method, " + EXCEPTIONS.size() + " have a reason");
  }
}
