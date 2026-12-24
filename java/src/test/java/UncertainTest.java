package com.ricemath.fluidfittings;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Measured values, correlated propagation and native outcomes in Java. */
public final class UncertainTest {
    private UncertainTest() {
    }

    static void check(boolean ok, String what) {
        if (!ok) {
            System.err.println("UncertainTest: failed: " + what);
            System.exit(1);
        }
    }

    static void rejects(double u) {
        try {
            new Measured(1.0, u);
            check(false, "no exception for std_dev " + u);
        } catch (FluidFittingsException e) {
            check(e.field().equals("std_dev"), "field " + e.field());
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
    }

    static double variance(double[] g, double[] u, double[] r) {
        double s = 0.0;
        for (int i = 0; i < g.length; i++) {
            for (int j = 0; j < g.length; j++) {
                s += g[i] * g[j] * u[i] * u[j] * r[i * g.length + j];
            }
        }
        return s;
    }

    public static void main(String[] args) {
        // Validate measured inputs.
        check(new Measured(2.0, 0.0).stdDev() == 0.0, "zero deviation kept");
        check(new Measured(2.5, 0.1).value() == 2.5, "value kept");
        check(Measured.exact(3.0).stdDev() == 0.0 && Measured.exact(3.0).value() == 3.0, "exact");
        rejects(-0.1);
        rejects(Double.POSITIVE_INFINITY);
        rejects(Double.NaN);

        // Propagate correlated inputs.
        double[] x = {2.0, 1000.0, 3.0};
        double[] u = {0.1, 5.0, 0.2};
        double[] identity = {1, 0, 0, 0, 1, 0, 0, 0, 1};
        double[] corr = {1, 0.5, -0.25, 0.5, 1, 0.3, -0.25, 0.3, 1};
        MeasuredResult a = Uncertain.pressureDropPropagate(x, u, null);
        MeasuredResult b = Uncertain.pressureDropPropagate(x, u, identity);
        MeasuredResult c = Uncertain.pressureDropPropagate(x, u, corr);
        check(a.stdDev() == b.stdDev(), "null equals identity");
        double[] g = c.gradients();
        check(Math.abs(g[0] - x[1] * x[2] * x[2] / 2.0) < 1e-9 * Math.abs(g[0]), "gradient order");
        double va = variance(a.gradients(), u, identity);
        check(Math.abs(a.stdDev() * a.stdDev() - va) <= 1e-9 * va, "identity variance");
        double vc = variance(g, u, corr);
        check(Math.abs(c.stdDev() * c.stdDev() - vc) <= 1e-9 * vc, "correlated variance");
        check(c.stdDev() != a.stdDev(), "correlation changes the deviation");
        double[] zero = {0, 0, 0};
        check(Uncertain.pressureDropPropagate(x, zero, corr).stdDev() == 0.0, "exact gives zero");
        check(Uncertain.pressureDropPropagate(x, zero, null).value() == a.value(), "same value");
        check(c.inputNames().equals(List.of("k", "rho", "v")), "input names");

        // Expose native outcomes: error with the native reason and name.
        try {
            Uncertain.entranceAngledPropagate(new double[] {-1.0}, new double[] {0.1}, null);
            check(false, "no exception for angle -1");
        } catch (FluidFittingsException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            check(e.field().equals("angle"), "field " + e.field());
            check(!e.reason().isEmpty(), "reason kept");
        }
        // Unavailable output.
        MeasuredResult n = Uncertain.fromNote(new String[] {"a", "b"}, Double.NaN, Double.NaN,
                2, new double[] {Double.NaN, Double.NaN});
        check(!n.isAvailable(), "unavailable flag");
        try {
            n.value();
            check(false, "no exception for unavailable value");
        } catch (FluidFittingsException e) {
            check(e.kind() == ErrorKind.UNAVAILABLE, "unavailable kind " + e.kind());
            check(e.field().equals("result"), "output name " + e.field());
        }
        try {
            n.stdDev();
            check(false, "no exception for unavailable stdDev");
        } catch (FluidFittingsException e) {
            check(e.kind() == ErrorKind.UNAVAILABLE, "unavailable kind");
        }
        // near_limit: success, warning list, toString, one WARNING log.
        List<LogRecord> seen = new ArrayList<>();
        Handler handler = new Handler() {
            @Override
            public void publish(LogRecord r) {
                seen.add(r);
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        Logger log = Logger.getLogger("com.ricemath.fluidfittings");
        log.addHandler(handler);
        MeasuredResult w = Uncertain.entranceAngledPropagate(new double[] {89.9},
                new double[] {0.1}, null);
        log.removeHandler(handler);
        check(w.isAvailable(), "near_limit is a success");
        check(w.warnings().equals(List.of("near_limit: angle")), "warnings " + w.warnings());
        check(w.toString().contains("near_limit: angle"), "toString " + w);
        check(seen.size() == 1 && seen.get(0).getLevel() == Level.WARNING, "one WARNING: " + seen.size());
        check(Double.isFinite(w.value()), "value finite");
        System.out.println("UncertainTest: ok");
    }
}
