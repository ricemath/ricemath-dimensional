package com.ricemath.dimensional;

/** Prints the platform name that the loader uses for the folder native/. */
public final class PlatformName {
  private PlatformName() {}

  /**
   * Prints the name.
   *
   * @param args not used
   */
  public static void main(String[] args) {
    System.out.println(Library.platform());
  }
}
