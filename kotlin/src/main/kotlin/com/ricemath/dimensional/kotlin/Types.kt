package com.ricemath.dimensional.kotlin

import com.ricemath.dimensional.UncertainResult

/** A kind of measurement as seven whole exponents (mass, length, time, current, temperature, amount, light). */
typealias Dimension = com.ricemath.dimensional.Dimension

/** An exact fraction with the fields `num` and `den`. */
typealias Rational = com.ricemath.dimensional.Rational

/** A reduced matrix that shows which variables are independent. */
typealias Echelon = com.ricemath.dimensional.Echelon

/** One measurement in the definition of a named number. */
typealias Factor = com.ricemath.dimensional.Factor

/** An entry of the catalog of named dimensionless numbers. */
typealias NamedNumber = com.ricemath.dimensional.NamedNumber

/** A measured input: a value and its standard deviation. */
typealias Measured = com.ricemath.dimensional.Measured

/** A note about one input of a propagation. A note is not an error. */
typealias Warning = com.ricemath.dimensional.Warning

/** The error that the library throws when it rejects a call. */
typealias DimensionalException = com.ricemath.dimensional.DimensionalException

/**
 * The result of a call with measured inputs, with field names.
 *
 * @property value the plain result; it is always set.
 * @property stdDev the standard deviation of the result, or null when [isAvailable] is false.
 * @property gradient the partial derivatives in input order, or null when [isAvailable] is false.
 * @property warnings the notes about the inputs; a note is not an error.
 * @property reason why the standard deviation is not available, or null when it is available.
 */
data class UncertainValue(
    val value: Double,
    val stdDev: Double?,
    val gradient: DoubleArray?,
    val warnings: List<Warning>,
    val reason: String?,
) {
    /** True when the standard deviation and the gradient can be read. */
    val isAvailable: Boolean
        get() = stdDev != null

    override fun equals(other: Any?): Boolean =
        other is UncertainValue &&
            value == other.value &&
            stdDev == other.stdDev &&
            (gradient contentEquals other.gradient) &&
            warnings == other.warnings &&
            reason == other.reason

    override fun hashCode(): Int =
        31 * (31 * value.hashCode() + (stdDev?.hashCode() ?: 0)) + (gradient?.contentHashCode() ?: 0)
}

/**
 * Turns the Java result of a propagation into an [UncertainValue].
 *
 * @receiver the Java result.
 * @return the result with field names.
 */
fun UncertainResult.toUncertainValue(): UncertainValue =
    if (isAvailable) {
        UncertainValue(value(), stdDev(), gradient(), warnings(), null)
    } else {
        val why =
            try {
                stdDev()
                ""
            } catch (e: DimensionalException) {
                e.reason()
            }
        UncertainValue(value(), null, null, warnings(), why)
    }

/**
 * Makes a measured input.
 *
 * @param value the value.
 * @param stdDev the standard deviation; finite and not negative, 0 for an exact input.
 * @return the measured input.
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
