package com.ricemath.fluidfittings;

/**
 * A value with its standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation: finite and not negative; zero for an exact value
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard deviation.
     *
     * @throws FluidFittingsException with the field std_dev when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw FluidFittingsException.binding(ErrorKind.INVALID_INPUT, "std_dev",
                    "the standard deviation must be finite and not negative");
        }
    }

    /**
     * Makes an exact value, with a standard deviation of zero.
     *
     * @param x the value
     * @return the exact value
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
