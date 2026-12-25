package com.ricemath.fluidfittings;

import java.util.List;

/** Runs the uncertainty examples of java/README.md and checks the documented outputs. */
public final class DocExampleTest {
    private DocExampleTest() {
    }

    static void check(boolean ok, String what) {
        if (!ok) {
            System.err.println("DocExampleTest: failed: " + what);
            System.exit(1);
        }
    }

    public static void main(String[] args) {
        // Plain and measured calls side by side.
        double plain = FluidFittings.cvToK(10.0, 0.05);
        MeasuredResult measured = FluidFittings.cvToK(new Measured(10.0, 0.5), Measured.exact(0.05));
        check(String.format("%.6f", plain).equals("133.562642"), "plain " + plain);
        check(Double.doubleToRawLongBits(measured.value()) == Double.doubleToRawLongBits(plain), "bits");
        check(String.format("%.6f", measured.stdDev()).equals("13.356264"), "stdDev " + measured.stdDev());
        check(String.format("%.6f", measured.gradients()[0]).equals("-26.712528"), "gradient");

        // Measured.exact: a zero standard deviation.
        MeasuredResult exact = FluidFittings.cvToK(Measured.exact(10.0), Measured.exact(0.05));
        check(exact.stdDev() == 0.0, "exact");

        // Warning near an input limit.
        MeasuredResult near = FluidFittings.entranceAngled(new Measured(89.9, 0.1));
        check(near.warnings().equals(List.of("near_limit: angle")), "warning " + near.warnings());

        // An input with no valid value throws, naming the input and the reason.
        try {
            FluidFittings.entranceAngled(new Measured(-1.0, 0.1));
            check(false, "no exception");
        } catch (FluidFittingsException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("angle"), "error " + e);
        }

        // An unavailable output throws when read.
        MeasuredResult none = Uncertain.fromNote(new String[] {"a", "b"},
                Double.NaN, Double.NaN, 2, new double[] {Double.NaN, Double.NaN});
        check(!none.isAvailable(), "unavailable");
        try {
            none.value();
            check(false, "no exception for unavailable");
        } catch (FluidFittingsException e) {
            check(e.kind() == ErrorKind.UNAVAILABLE, "unavailable kind");
        }
        System.out.println("DocExampleTest: ok");
    }
}
