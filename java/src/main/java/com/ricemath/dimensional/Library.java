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
      throw new UnsatisfiedLinkError(
          "The C library was not found. Set the system property "
              + PROPERTY
              + " or the environment variable "
              + ENVIRONMENT
              + " to the file "
              + fileName()
              + ", or put that file on the system library path.");
    }
  }

  private static Optional<Path> unpack() {
    String system = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).replace(' ', '-');
    String machine = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
    String resource = "/native/" + system + "-" + machine + "/" + fileName();
    try (InputStream in = Library.class.getResourceAsStream(resource)) {
      if (in == null) {
        return Optional.empty();
      }
      Path dir = Files.createTempDirectory("ricemath-dimensional");
      Path file = dir.resolve(fileName());
      Files.copy(in, file);
      file.toFile().deleteOnExit();
      dir.toFile().deleteOnExit();
      return Optional.of(file);
    } catch (IOException e) {
      return Optional.empty();
    }
  }
}
