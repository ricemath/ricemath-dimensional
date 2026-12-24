package com.ricemath.dimensional;

/**
 * The error of a call that the C library rejects.
 *
 * <p>The exception names the kind of error and holds the fields of the C error detail. A status code
 * of the C library is never given back as a number.
 */
public final class DimensionalException extends RuntimeException {
  private static final long serialVersionUID = 1L;

  /** The kind of an error. */
  public enum Kind {
    /** An input breaks one of its rules. */
    INVALID_INPUT,
    /** The result has no value, for example when it overflows. */
    NO_VALUE,
    /** A pointer that the library needs was null. */
    NULL_POINTER,
    /** The library stopped a panic before it reached the caller. */
    PANIC,
    /** A standard deviation is negative, infinite or not a number. */
    BAD_STD_DEV,
    /** A correlation matrix breaks its rules. */
    BAD_CORRELATION,
    /** An output has no usable uncertainty, so it cannot be read. */
    UNAVAILABLE,
    /** The library gave a code that this binding does not know. */
    UNKNOWN_ERROR
  }

  /** The kind of the error. */
  private final Kind kind;
  /** The position of the C parameter, or -1. */
  private final int parameter;
  /** The name of the input field. */
  private final String field;
  /** The reason in plain words. */
  private final String reason;
  /** The flags of the detail fields that are set. */
  private final int set;
  /** The expected whole number. */
  private final long expected;
  /** The found whole number. */
  private final long found;
  /** The position in a list. */
  private final long index;
  /** The expected number with a fraction. */
  private final double expectedValue;
  /** The found number with a fraction. */
  private final double foundValue;

  /** Builds the error of one named input without C detail fields. */
  static DimensionalException of(Kind kind, String field, String reason) {
    return new DimensionalException(kind, -1, field, reason, 0, 0, 0, 0, 0.0, 0.0);
  }

  DimensionalException(
      Kind kind,
      int parameter,
      String field,
      String reason,
      int set,
      long expected,
      long found,
      long index,
      double expectedValue,
      double foundValue) {
    super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
    this.kind = kind;
    this.parameter = parameter;
    this.field = field;
    this.reason = reason;
    this.set = set;
    this.expected = expected;
    this.found = found;
    this.index = index;
    this.expectedValue = expectedValue;
    this.foundValue = foundValue;
  }

  /**
   * Returns the kind of the error.
   *
   * @return the kind
   */
  public Kind kind() {
    return kind;
  }

  /**
   * Returns the zero-based position of the C parameter that caused the error.
   *
   * @return the position, or -1 when no parameter applies
   */
  public int parameter() {
    return parameter;
  }

  /**
   * Returns the name of the input field that broke a rule.
   *
   * @return the name, or an empty string when none is given
   */
  public String field() {
    return field;
  }

  /**
   * Returns the reason in plain words.
   *
   * @return the reason, or an empty string when none is given
   */
  public String reason() {
    return reason;
  }

  /**
   * Tells whether the error has an expected whole number.
   *
   * @return true when {@link #expected()} is set
   */
  public boolean hasExpected() {
    return (set & 1) != 0;
  }

  /**
   * Tells whether the error has a found whole number.
   *
   * @return true when {@link #found()} is set
   */
  public boolean hasFound() {
    return (set & 2) != 0;
  }

  /**
   * Tells whether the error has an index.
   *
   * @return true when {@link #index()} is set
   */
  public boolean hasIndex() {
    return (set & 4) != 0;
  }

  /**
   * Tells whether the error has an expected number with a fraction.
   *
   * @return true when {@link #expectedValue()} is set
   */
  public boolean hasExpectedValue() {
    return (set & 8) != 0;
  }

  /**
   * Tells whether the error has a found number with a fraction.
   *
   * @return true when {@link #foundValue()} is set
   */
  public boolean hasFoundValue() {
    return (set & 16) != 0;
  }

  /**
   * Returns the expected whole number, such as a length.
   *
   * @return the number; read it only when {@link #hasExpected()} is true
   */
  public long expected() {
    return expected;
  }

  /**
   * Returns the found whole number, such as a length.
   *
   * @return the number; read it only when {@link #hasFound()} is true
   */
  public long found() {
    return found;
  }

  /**
   * Returns the position in a list where the error occurred.
   *
   * @return the position; read it only when {@link #hasIndex()} is true
   */
  public long index() {
    return index;
  }

  /**
   * Returns the expected number with a fraction.
   *
   * @return the number; read it only when {@link #hasExpectedValue()} is true
   */
  public double expectedValue() {
    return expectedValue;
  }

  /**
   * Returns the found number with a fraction.
   *
   * @return the number; read it only when {@link #hasFoundValue()} is true
   */
  public double foundValue() {
    return foundValue;
  }
}
