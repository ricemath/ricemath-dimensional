package com.ricemath.dimensional;

/**
 * One measurement in the definition of a named number.
 *
 * @param dimension the kind of measurement
 * @param exponent the power of the measurement in the product
 * @param name the short name of the measurement
 */
public record Factor(Dimension dimension, int exponent, String name) {}
