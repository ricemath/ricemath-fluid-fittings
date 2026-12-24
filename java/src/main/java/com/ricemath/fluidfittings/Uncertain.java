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
    private static MethodHandle handle(String symbol) {
        MemoryLayout[] a = new MemoryLayout[8];
        Arrays.fill(a, ValueLayout.ADDRESS);
        return LINKER.downcallHandle(Library.find(symbol),
                FunctionDescriptor.of(ValueLayout.JAVA_INT, a));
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
        int n = names.length;
        if (value.length != n || stdDev.length != n) {
            throw FluidFittingsException.binding(ErrorKind.INVALID_INPUT, "value",
                    "expected " + n + " inputs and " + n + " standard deviations");
        }
        if (corr != null && corr.length != n * n) {
            throw FluidFittingsException.binding(ErrorKind.INVALID_INPUT, "corr",
                    "expected " + (n * n) + " correlations, row-major");
        }
        MethodHandle h = handle("rm_fluidfittings_" + function + "_propagate");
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
            int status = (int) h.invokeExact(v, u, r, outValue, outStd, outNote, grad, detail);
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
}
