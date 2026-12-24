package com.ricemath.fluidfittings;

import java.lang.System.Logger;
import java.lang.System.Logger.Level;
import java.util.List;

/** The result of a propagation: a value, its standard deviation, gradients and warnings. */
public final class MeasuredResult {
    private static final Logger LOG = System.getLogger("com.ricemath.fluidfittings");

    private final String output;
    private final double value;
    private final double stdDev;
    private final boolean available;
    private final double[] gradients;
    private final List<String> warnings;
    private final List<String> inputs;

    MeasuredResult(String output, double value, double stdDev, boolean available,
            double[] gradients, List<String> warnings, List<String> inputs) {
        this.output = output;
        this.value = value;
        this.stdDev = stdDev;
        this.available = available;
        this.gradients = gradients.clone();
        this.warnings = List.copyOf(warnings);
        this.inputs = List.copyOf(inputs);
        if (!this.warnings.isEmpty()) {
            LOG.log(Level.WARNING, output + ": " + String.join("; ", this.warnings));
        }
    }

    private void need() {
        if (!available) {
            throw FluidFittingsException.binding(ErrorKind.UNAVAILABLE, output,
                    "the output is unavailable");
        }
    }

    /**
     * Tells if the output has a value.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return available;
    }

    /**
     * Gives the value.
     *
     * @return the value
     * @throws FluidFittingsException with kind UNAVAILABLE when the output is not available
     */
    public double value() {
        need();
        return value;
    }

    /**
     * Gives the standard deviation.
     *
     * @return the standard deviation
     * @throws FluidFittingsException with kind UNAVAILABLE when the output is not available
     */
    public double stdDev() {
        need();
        return stdDev;
    }

    /**
     * Gives the gradient of the output, in the order of the inputs.
     *
     * @return a copy of the gradient
     * @throws FluidFittingsException with kind UNAVAILABLE when the output is not available
     */
    public double[] gradients() {
        need();
        return gradients.clone();
    }

    /**
     * Gives the names of the inputs, in order.
     *
     * @return the input names
     */
    public List<String> inputNames() {
        return inputs;
    }

    /**
     * Gives the warnings of a successful result, for example {@code near_limit: angle}.
     *
     * @return the warnings; empty when there is none
     */
    public List<String> warnings() {
        return warnings;
    }

    @Override
    public String toString() {
        String body = available ? output + " = " + value + " +/- " + stdDev : output + " unavailable";
        return warnings.isEmpty() ? body : body + " " + warnings;
    }
}
