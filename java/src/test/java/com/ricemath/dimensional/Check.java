package com.ricemath.dimensional;

/** Small checks for the test programs; a failed check throws an error that ends the program. */
final class Check {
  private Check() {}

  static void that(boolean condition, String message) {
    if (!condition) {
      throw new AssertionError(message);
    }
  }

  static void equal(Object expected, Object actual, String message) {
    if (!expected.equals(actual)) {
      throw new AssertionError(message + ": expected " + expected + " but found " + actual);
    }
  }
}
