package com.ricemath.fluidfittings;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.Arrays;

/** Every plain method with real inputs has a same-name overload that takes Measured inputs. */
public final class OverloadTest {
    private OverloadTest() {
    }

    static void check(boolean ok, String what) {
        if (!ok) {
            System.err.println("OverloadTest: failed: " + what);
            System.exit(1);
        }
    }

    static boolean isPlain(Class<?> t) {
        return t == double.class;
    }

    public static void main(String[] args) throws Exception {
        int covered = 0;
        for (Method m : FluidFittings.class.getDeclaredMethods()) {
            if (!Modifier.isPublic(m.getModifiers()) || m.getReturnType() != double.class
                    || m.getParameterCount() == 0) {
                continue;
            }
            Class<?>[] p = m.getParameterTypes();
            Class<?>[] q = new Class<?>[p.length];
            for (int i = 0; i < p.length; i++) {
                q[i] = isPlain(p[i]) ? Measured.class : p[i];
            }
            Method o = FluidFittings.class.getMethod(m.getName(), q);
            check(o.getReturnType() == MeasuredResult.class, m.getName() + " returns MeasuredResult");
            covered++;
        }
        check(covered == 36, "scoped methods covered: " + covered);

        // Nominal bits equal the plain result; exact inputs give zero deviation.
        MeasuredResult a = FluidFittings.changeKBasis(Measured.exact(0.5), Measured.exact(0.1),
                Measured.exact(0.2));
        check(Double.doubleToRawLongBits(a.value())
                == Double.doubleToRawLongBits(FluidFittings.changeKBasis(0.5, 0.1, 0.2)), "bits");
        check(a.stdDev() == 0.0, "exact stdDev");
        MeasuredResult b = FluidFittings.cvToK(new Measured(10.0, 0.5), Measured.exact(0.05));
        check(Double.doubleToRawLongBits(b.value())
                == Double.doubleToRawLongBits(FluidFittings.cvToK(10.0, 0.05)), "cvToK bits");
        check(Math.abs(b.stdDev() - 0.5 * Math.abs(b.gradients()[0])) < 1e-12, "stdDev from gradient");

        // Fixed taps and meter take the C-side position.
        MeasuredResult c = FluidFittings.orificeCoefficient(new Measured(0.07, 1e-4),
                new Measured(0.035, 1e-4), new Measured(1e5, 100.0), Taps.FLANGE);
        check(Double.doubleToRawLongBits(c.value()) == Double.doubleToRawLongBits(
                FluidFittings.orificeCoefficient(0.07, 0.035, 1e5, Taps.FLANGE)), "taps bits");
        check(c.gradients().length == 3, "taps gradient " + Arrays.toString(c.gradients()));
        MeasuredResult f = FluidFittings.massFlow(Meter.ORIFICE_CORNER, Measured.exact(0.07112),
                Measured.exact(0.03556), new Measured(1000.0, 10.0), Measured.exact(998.0),
                Measured.exact(0.001), Measured.exact(0.99));
        check(Double.doubleToRawLongBits(f.value()) == Double.doubleToRawLongBits(
                FluidFittings.massFlow(Meter.ORIFICE_CORNER, 0.07112, 0.03556, 1000.0, 998.0, 0.001,
                        0.99)), "meter bits");
        check(f.stdDev() > 0.0, "meter stdDev");

        // Correlation through the array method uses the full covariance sum.
        MeasuredResult r = Uncertain.pressureDropPropagate(new double[] {1.0, 998.0, 2.0},
                new double[] {0.1, 1.0, 0.1}, new double[] {1, 0, 0, 0, 1, 0, 0, 0, 1});
        check(r.stdDev() > 0.0, "propagate");

        // A nominal value outside its range raises the plain-call reason.
        try {
            FluidFittings.entranceAngled(new Measured(-1.0, 0.1));
            check(false, "no exception");
        } catch (FluidFittingsException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("angle"), "range " + e);
        }
        // Two deviations from a limit gives a near_limit warning.
        MeasuredResult w = FluidFittings.entranceAngled(new Measured(89.9, 0.1));
        check(w.warnings().equals(java.util.List.of("near_limit: angle")), "near_limit " + w.warnings());
        System.out.println("OverloadTest: ok");
    }
}
