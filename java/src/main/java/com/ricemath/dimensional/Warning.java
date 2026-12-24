package com.ricemath.dimensional;

/**
 * A note about one input of a propagation. A note is not an error.
 *
 * @param kind the kind of the note
 * @param input the zero-based position of the input, or -1 when no input applies
 */
public record Warning(Kind kind, int input) {
  /** The kind of a note. */
  public enum Kind {
    /** The two-standard-deviation interval of an input reaches a domain boundary. */
    NEAR_LIMIT,
    /** No linear uncertainty exists. */
    UNAVAILABLE
  }

  @Override
  public String toString() {
    return kind.name().toLowerCase(java.util.Locale.ROOT) + " at input " + input;
  }
}
