// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.fluidfittings.kotlin

import com.ricemath.fluidfittings.ErrorKind as JavaErrorKind
import com.ricemath.fluidfittings.FluidFittingsException as JavaException
import com.ricemath.fluidfittings.Measured as JavaMeasured
import com.ricemath.fluidfittings.MeasuredResult as JavaMeasuredResult
import com.ricemath.fluidfittings.Meter as JavaMeter
import com.ricemath.fluidfittings.Taps as JavaTaps

/** The kind of an error of the library: INVALID_INPUT, NO_VALUE and others. */
typealias ErrorKind = JavaErrorKind

/** The error that a call throws when the C library rejects an input. It is unchecked. */
typealias FluidFittingsException = JavaException

/** The kind of flow meter. */
typealias Meter = JavaMeter

/** Where the pressure taps of an orifice plate are. */
typealias Taps = JavaTaps

/**
 * A value with its standard deviation.
 *
 * @property value the value
 * @property stdDev the standard deviation: finite and not negative; zero for an exact value
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    /** Makes the Java form of this value. It throws when the standard deviation is not valid. */
    internal fun toJava(): JavaMeasured = JavaMeasured(value, stdDev)

    companion object {
        /**
         * Makes an exact value, with a standard deviation of zero.
         *
         * @param value the value
         * @return the exact value
         */
        fun exact(value: Double): Measured = Measured(value, 0.0)
    }
}

/**
 * The result of a propagation.
 *
 * @property available false when the C library gives no value for the output
 * @property value the value, or null when the output is not available
 * @property stdDev the standard deviation, or null when the output is not available
 * @property gradients the gradient of the output for each input, in order
 * @property inputNames the names of the inputs, in order
 * @property warnings the notes of a successful result, for example `near_limit: angle`
 */
data class MeasuredResult(
    val available: Boolean,
    val value: Double?,
    val stdDev: Double?,
    val gradients: List<Double>,
    val inputNames: List<String>,
    val warnings: List<String>,
)

/** Reads the Java result into the Kotlin result. */
internal fun JavaMeasuredResult.toKotlin(): MeasuredResult {
    val ok = isAvailable()
    return MeasuredResult(
        available = ok,
        value = if (ok) value() else null,
        stdDev = if (ok) stdDev() else null,
        gradients = if (ok) gradients().toList() else emptyList(),
        inputNames = inputNames(),
        warnings = warnings(),
    )
}
