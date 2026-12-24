package com.ricemath.fluidfittings;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/**
 * Lower-level propagation methods. Each calls the C function of the same name ending
 * {@code _propagate}. The arrays hold the inputs in the order of the plain method.
 */
public final class Uncertain {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final int NOTE_NEAR_LIMIT = 1;
    private static final int NOTE_UNAVAILABLE = 2;

    private Uncertain() {
    }

    // FFM is the native boundary; the descriptor matches the C header.
    @SuppressWarnings("restricted")
    private static MethodHandle handle(String symbol, int fixed) {
        MemoryLayout[] a = new MemoryLayout[fixed == 0 ? 8 : 9];
        Arrays.fill(a, ValueLayout.ADDRESS);
        if (fixed == 1 || fixed == 2) {
            a[fixed == 1 ? 0 : 2] = ValueLayout.JAVA_INT;
        }
        return LINKER.downcallHandle(Library.find(symbol),
                FunctionDescriptor.of(ValueLayout.JAVA_INT, a));
    }

    /**
     * Collects the values of measured inputs.
     *
     * @param m the inputs
     * @return their values, in order
     */
    static double[] values(Measured... m) {
        double[] r = new double[m.length];
        for (int i = 0; i < m.length; i++) {
            r[i] = m[i].value();
        }
        return r;
    }

    /**
     * Collects the standard deviations of measured inputs.
     *
     * @param m the inputs
     * @return their standard deviations, in order
     */
    static double[] deviations(Measured... m) {
        double[] r = new double[m.length];
        for (int i = 0; i < m.length; i++) {
            r[i] = m[i].stdDev();
        }
        return r;
    }

    static MeasuredResult fromNote(String[] names, double value, double stdDev, int note,
            double[] gradient) {
        int kind = note & 255;
        int k = (note >> 8) - 1;
        String input = k >= 0 && k < names.length ? names[k] : "";
        List<String> warnings = new ArrayList<>();
        if (kind == NOTE_NEAR_LIMIT) {
            warnings.add(input.isEmpty() ? "near_limit" : "near_limit: " + input);
        }
        return new MeasuredResult("result", value, stdDev, kind != NOTE_UNAVAILABLE, gradient,
                warnings, List.of(names));
    }

    private static MeasuredResult call(String function, String[] names, double[] value,
            double[] stdDev, double[] corr) {
        return call(function, names, -1, -1, value, stdDev, corr);
    }

    private static MeasuredResult call(String function, String[] names, int meter, int taps,
            double[] value, double[] stdDev, double[] corr) {
        int n = names.length;
        if (value.length != n || stdDev.length != n) {
            throw FluidFittingsException.binding(ErrorKind.INVALID_INPUT, "value",
                    "expected " + n + " inputs and " + n + " standard deviations");
        }
        if (corr != null && corr.length != n * n) {
            throw FluidFittingsException.binding(ErrorKind.INVALID_INPUT, "corr",
                    "expected " + (n * n) + " correlations, row-major");
        }
        int fixed = meter >= 0 ? 1 : taps >= 0 ? 2 : 0;
        MethodHandle h = handle("rm_fluidfittings_" + function + "_propagate", fixed);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, value);
            MemorySegment u = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDev);
            MemorySegment r = corr == null ? MemorySegment.NULL
                    : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, corr);
            MemorySegment outValue = arena.allocate(8, 8);
            MemorySegment outStd = arena.allocate(8, 8);
            MemorySegment outNote = arena.allocate(4, 4);
            MemorySegment grad = arena.allocate(8L * n, 8);
            MemorySegment detail = arena.allocate(FluidFittingsException.DETAIL_SIZE, 8);
            int status;
            if (fixed == 1) {
                status = (int) h.invokeExact(meter, v, u, r, outValue, outStd, outNote, grad, detail);
            } else if (fixed == 2) {
                status = (int) h.invokeExact(v, u, taps, r, outValue, outStd, outNote, grad, detail);
            } else {
                status = (int) h.invokeExact(v, u, r, outValue, outStd, outNote, grad, detail);
            }
            if (status != 0) {
                throw FluidFittingsException.fromDetail(status, detail);
            }
            return fromNote(names, outValue.get(ValueLayout.JAVA_DOUBLE, 0),
                    outStd.get(ValueLayout.JAVA_DOUBLE, 0), outNote.get(ValueLayout.JAVA_INT, 0),
                    grad.toArray(ValueLayout.JAVA_DOUBLE));
        } catch (FluidFittingsException e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("call of " + function + " failed", t);
        }
    }

    /**
     * Propagates uncertainty through {@code change_k_basis}.
     *
     * @param value k1, d1, d2
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult changeKBasisPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("change_k_basis", new String[] {"k1", "d1", "d2"}, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code pressure_drop}.
     *
     * @param value k, rho, v
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult pressureDropPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("pressure_drop", new String[] {"k", "rho", "v"}, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code k_from_pressure_drop}.
     *
     * @param value dp, rho, v
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kFromPressureDropPropagate(double[] value, double[] stdDev,
            double[] corr) {
        return call("k_from_pressure_drop", new String[] {"dp", "rho", "v"}, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code entrance_angled}.
     *
     * @param value angle
     * @param stdDev the standard deviation
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceAngledPropagate(double[] value, double[] stdDev,
            double[] corr) {
        return call("entrance_angled", new String[] {"angle"}, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code cv_to_kv}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult cvToKvPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("cv_to_kv", new String[] {"cv"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code kv_to_cv}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kvToCvPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("kv_to_cv", new String[] {"kv"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code k_to_kv}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kToKvPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("k_to_kv", new String[] {"k", "d"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code kv_to_k}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kvToKPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("kv_to_k", new String[] {"kv", "d"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code k_to_cv}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kToCvPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("k_to_cv", new String[] {"k", "d"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code cv_to_k}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult cvToKPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("cv_to_k", new String[] {"cv", "d"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code expansion_sudden}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult expansionSuddenPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("expansion_sudden", new String[] {"d1", "d2"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code entrance_rounded}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceRoundedPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("entrance_rounded", new String[] {"d", "rc"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code entrance_beveled}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceBeveledPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("entrance_beveled", new String[] {"d", "l", "angle"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code entrance_distance}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceDistancePropagate(double[] value, double[] stdDev, double[] corr) {
        return call("entrance_distance", new String[] {"d", "t"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code contraction_sudden}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult contractionSuddenPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("contraction_sudden", new String[] {"d1", "d2"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code contraction_rounded}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult contractionRoundedPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("contraction_rounded", new String[] {"d1", "d2", "rc"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code contraction_conical}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult contractionConicalPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("contraction_conical", new String[] {"d1", "d2", "angle", "fd"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code diffuser_conical}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult diffuserConicalPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("diffuser_conical", new String[] {"d1", "d2", "angle", "fd"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code bend_rounded}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult bendRoundedPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("bend_rounded", new String[] {"d", "rc", "angle", "fd"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code bend_miter}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult bendMiterPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("bend_miter", new String[] {"angle"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code orifice_expansibility}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeExpansibilityPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("orifice_expansibility", new String[] {"d", "d_o", "p1", "p2", "kappa"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code orifice_pressure_loss}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificePressureLossPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("orifice_pressure_loss", new String[] {"d", "d_o", "c", "dp"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code orifice_loss_coefficient}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeLossCoefficientPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("orifice_loss_coefficient", new String[] {"d", "d_o", "c"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code isa_1932_nozzle_coefficient}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult isa1932NozzleCoefficientPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("isa_1932_nozzle_coefficient", new String[] {"d", "d_o", "re_d"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code long_radius_nozzle_coefficient}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult longRadiusNozzleCoefficientPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("long_radius_nozzle_coefficient", new String[] {"d", "d_o", "re_d"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code venturi_nozzle_coefficient}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult venturiNozzleCoefficientPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("venturi_nozzle_coefficient", new String[] {"d", "d_o"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code nozzle_expansibility}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult nozzleExpansibilityPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("nozzle_expansibility", new String[] {"d", "d_o", "p1", "p2", "kappa"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code orifice_coefficient}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param taps the fixed taps
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeCoefficientPropagate(double[] value, double[] stdDev, Taps taps, double[] corr) {
        return call("orifice_coefficient", new String[] {"d", "d_o", "re_d"}, -1, taps.code(), value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code mass_flow}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param meter the fixed meter
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult massFlowPropagate(Meter meter, double[] value, double[] stdDev, double[] corr) {
        return call("mass_flow", new String[] {"d", "d_o", "dp", "rho", "mu", "epsilon"}, meter.code(), -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code differential_pressure}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param meter the fixed meter
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult differentialPressurePropagate(Meter meter, double[] value, double[] stdDev, double[] corr) {
        return call("differential_pressure", new String[] {"d", "d_o", "qm", "rho", "mu", "epsilon"}, meter.code(), -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code contraction_beveled}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult contractionBeveledPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("contraction_beveled", new String[] {"d1", "d2", "l", "angle"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code diffuser_curved}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult diffuserCurvedPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("diffuser_curved", new String[] {"d1", "d2", "l"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code diffuser_pipe_reducer}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult diffuserPipeReducerPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("diffuser_pipe_reducer", new String[] {"d1", "d2", "l", "fd1", "fd2"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code entrance_beveled_orifice}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceBeveledOrificePropagate(double[] value, double[] stdDev, double[] corr) {
        return call("entrance_beveled_orifice", new String[] {"d", "d_o", "l", "angle"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code orifice_quarter_circle_coefficient}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeQuarterCircleCoefficientPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("orifice_quarter_circle_coefficient", new String[] {"d", "d_o"}, -1, -1, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through {@code orifice_coefficient_from_loss}.
     *
     * @param value the real inputs in the order of the plain method
     * @param stdDev the standard deviations in the same order
     * @param corr the row-major correlation matrix, or null for the identity
     * @return the result
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeCoefficientFromLossPropagate(double[] value, double[] stdDev, double[] corr) {
        return call("orifice_coefficient_from_loss", new String[] {"d", "d_o", "k"}, -1, -1, value, stdDev, corr);
    }
}
