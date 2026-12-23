package com.ricemath.dimensional;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;
import java.util.Optional;

/** Finds the C library once and gives its symbols to the binding. */
@SuppressWarnings("restricted")
final class Library {
  static final String PROPERTY = "ricemath.dimensional.lib";
  static final String ENVIRONMENT = "RICEMATH_DIMENSIONAL_LIB";
  static final String BASE_NAME = "ricemath_dimensional_capi";

  private static SymbolLookup lookup;

  private Library() {}

  static String fileName() {
    return System.mapLibraryName(BASE_NAME);
  }

  static synchronized SymbolLookup lookup() {
    if (lookup == null) {
      lookup = load();
    }
    return lookup;
  }

  private static SymbolLookup load() {
    String named = System.getProperty(PROPERTY);
    if (named == null || named.isEmpty()) {
      named = System.getenv(ENVIRONMENT);
    }
    if (named != null && !named.isEmpty()) {
      return SymbolLookup.libraryLookup(Path.of(named), Arena.global());
    }
    Optional<Path> packed = unpack();
    if (packed.isPresent()) {
      return SymbolLookup.libraryLookup(packed.get(), Arena.global());
    }
    try {
      return SymbolLookup.libraryLookup(fileName(), Arena.global());
    } catch (IllegalArgumentException e) {
      throw new UnsatisfiedLinkError(missingMessage(platform()));
    }
  }

  /** Names the platform of this process as {@code <os>-<arch>}, for example {@code linux-x86_64}. */
  static String platform() {
    return platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
  }

  static String platform(String osName, String archName) {
    String os = osName.toLowerCase(Locale.ROOT);
    String arch = archName.toLowerCase(Locale.ROOT);
    if (os.startsWith("mac") || os.startsWith("darwin")) {
      os = "macos";
    } else if (os.startsWith("windows")) {
      os = "windows";
    } else if (os.startsWith("linux")) {
      os = "linux";
    } else {
      os = os.replace(' ', '-');
    }
    if (arch.equals("amd64") || arch.equals("x86_64")) {
      arch = "x86_64";
    } else if (arch.equals("arm64") || arch.equals("aarch64")) {
      arch = "aarch64";
    }
    return os + "-" + arch;
  }

  static String missingMessage(String platform) {
    return "The jar holds no C library for the platform "
        + platform
        + ", and none was found on the system library path. Set the system property "
        + PROPERTY
        + " or the environment variable "
        + ENVIRONMENT
        + " to the file "
        + fileName()
        + ".";
  }

  private static Optional<Path> unpack() {
    String resource = "/native/" + platform() + "/" + fileName();
    try (InputStream in = Library.class.getResourceAsStream(resource)) {
      if (in == null) {
        return Optional.empty();
      }
      Path dir = Files.createTempDirectory("ricemath-dimensional");
      Path file = dir.resolve(fileName());
      Files.copy(in, file);
      Runtime.getRuntime()
          .addShutdownHook(
              new Thread(
                  () -> {
                    file.toFile().delete();
                    dir.toFile().delete();
                  }));
      return Optional.of(file);
    } catch (IOException e) {
      return Optional.empty();
    }
  }
}
