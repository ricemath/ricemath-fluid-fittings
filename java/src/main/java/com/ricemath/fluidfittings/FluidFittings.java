package com.ricemath.fluidfittings;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Loss coefficients, flow meters and valve ratings for pipe fittings.
 * Each method calls the C library. A method with {@code double} arguments
 * computes in double precision. A method with {@code float} arguments
 * computes in single precision. Write {@code 1.0} for a double: the literal
 * {@code 1} is an int and picks the single precision method.
 */
public final class FluidFittings {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final Map<String, MethodHandle> HANDLES = new HashMap<>();

    static {
                HANDLES.put("rm_fluidfittings_cv_to_kv", handle("rm_fluidfittings_cv_to_kv", "d"));
        HANDLES.put("rm_fluidfittings_cv_to_kv_f32", handle("rm_fluidfittings_cv_to_kv_f32", "f"));
        HANDLES.put("rm_fluidfittings_kv_to_cv", handle("rm_fluidfittings_kv_to_cv", "d"));
        HANDLES.put("rm_fluidfittings_kv_to_cv_f32", handle("rm_fluidfittings_kv_to_cv_f32", "f"));
        HANDLES.put("rm_fluidfittings_k_to_kv", handle("rm_fluidfittings_k_to_kv", "dd"));
        HANDLES.put("rm_fluidfittings_k_to_kv_f32", handle("rm_fluidfittings_k_to_kv_f32", "ff"));
        HANDLES.put("rm_fluidfittings_kv_to_k", handle("rm_fluidfittings_kv_to_k", "dd"));
        HANDLES.put("rm_fluidfittings_kv_to_k_f32", handle("rm_fluidfittings_kv_to_k_f32", "ff"));
        HANDLES.put("rm_fluidfittings_k_to_cv", handle("rm_fluidfittings_k_to_cv", "dd"));
        HANDLES.put("rm_fluidfittings_k_to_cv_f32", handle("rm_fluidfittings_k_to_cv_f32", "ff"));
        HANDLES.put("rm_fluidfittings_cv_to_k", handle("rm_fluidfittings_cv_to_k", "dd"));
        HANDLES.put("rm_fluidfittings_cv_to_k_f32", handle("rm_fluidfittings_cv_to_k_f32", "ff"));
        HANDLES.put("rm_fluidfittings_change_k_basis", handle("rm_fluidfittings_change_k_basis", "ddd"));
        HANDLES.put("rm_fluidfittings_change_k_basis_f32", handle("rm_fluidfittings_change_k_basis_f32", "fff"));
        HANDLES.put("rm_fluidfittings_pressure_drop", handle("rm_fluidfittings_pressure_drop", "ddd"));
        HANDLES.put("rm_fluidfittings_pressure_drop_f32", handle("rm_fluidfittings_pressure_drop_f32", "fff"));
        HANDLES.put("rm_fluidfittings_k_from_pressure_drop", handle("rm_fluidfittings_k_from_pressure_drop", "ddd"));
        HANDLES.put("rm_fluidfittings_k_from_pressure_drop_f32", handle("rm_fluidfittings_k_from_pressure_drop_f32", "fff"));
        HANDLES.put("rm_fluidfittings_expansion_sudden", handle("rm_fluidfittings_expansion_sudden", "dd"));
        HANDLES.put("rm_fluidfittings_expansion_sudden_f32", handle("rm_fluidfittings_expansion_sudden_f32", "ff"));
        HANDLES.put("rm_fluidfittings_entrance_sharp", handle("rm_fluidfittings_entrance_sharp", ""));
        HANDLES.put("rm_fluidfittings_entrance_sharp_f32", handle("rm_fluidfittings_entrance_sharp_f32", ""));
        HANDLES.put("rm_fluidfittings_exit_normal", handle("rm_fluidfittings_exit_normal", ""));
        HANDLES.put("rm_fluidfittings_exit_normal_f32", handle("rm_fluidfittings_exit_normal_f32", ""));
        HANDLES.put("rm_fluidfittings_entrance_rounded", handle("rm_fluidfittings_entrance_rounded", "dd"));
        HANDLES.put("rm_fluidfittings_entrance_rounded_f32", handle("rm_fluidfittings_entrance_rounded_f32", "ff"));
        HANDLES.put("rm_fluidfittings_entrance_angled", handle("rm_fluidfittings_entrance_angled", "d"));
        HANDLES.put("rm_fluidfittings_entrance_angled_f32", handle("rm_fluidfittings_entrance_angled_f32", "f"));
        HANDLES.put("rm_fluidfittings_entrance_beveled", handle("rm_fluidfittings_entrance_beveled", "ddd"));
        HANDLES.put("rm_fluidfittings_entrance_beveled_f32", handle("rm_fluidfittings_entrance_beveled_f32", "fff"));
        HANDLES.put("rm_fluidfittings_entrance_distance", handle("rm_fluidfittings_entrance_distance", "dd"));
        HANDLES.put("rm_fluidfittings_entrance_distance_f32", handle("rm_fluidfittings_entrance_distance_f32", "ff"));
        HANDLES.put("rm_fluidfittings_contraction_sudden", handle("rm_fluidfittings_contraction_sudden", "dd"));
        HANDLES.put("rm_fluidfittings_contraction_sudden_f32", handle("rm_fluidfittings_contraction_sudden_f32", "ff"));
        HANDLES.put("rm_fluidfittings_contraction_rounded", handle("rm_fluidfittings_contraction_rounded", "ddd"));
        HANDLES.put("rm_fluidfittings_contraction_rounded_f32", handle("rm_fluidfittings_contraction_rounded_f32", "fff"));
        HANDLES.put("rm_fluidfittings_contraction_conical", handle("rm_fluidfittings_contraction_conical", "dddd"));
        HANDLES.put("rm_fluidfittings_contraction_conical_f32", handle("rm_fluidfittings_contraction_conical_f32", "ffff"));
        HANDLES.put("rm_fluidfittings_diffuser_conical", handle("rm_fluidfittings_diffuser_conical", "dddd"));
        HANDLES.put("rm_fluidfittings_diffuser_conical_f32", handle("rm_fluidfittings_diffuser_conical_f32", "ffff"));
        HANDLES.put("rm_fluidfittings_bend_rounded", handle("rm_fluidfittings_bend_rounded", "dddd"));
        HANDLES.put("rm_fluidfittings_bend_rounded_f32", handle("rm_fluidfittings_bend_rounded_f32", "ffff"));
        HANDLES.put("rm_fluidfittings_bend_miter", handle("rm_fluidfittings_bend_miter", "d"));
        HANDLES.put("rm_fluidfittings_bend_miter_f32", handle("rm_fluidfittings_bend_miter_f32", "f"));
        HANDLES.put("rm_fluidfittings_orifice_expansibility", handle("rm_fluidfittings_orifice_expansibility", "ddddd"));
        HANDLES.put("rm_fluidfittings_orifice_expansibility_f32", handle("rm_fluidfittings_orifice_expansibility_f32", "fffff"));
        HANDLES.put("rm_fluidfittings_orifice_pressure_loss", handle("rm_fluidfittings_orifice_pressure_loss", "dddd"));
        HANDLES.put("rm_fluidfittings_orifice_pressure_loss_f32", handle("rm_fluidfittings_orifice_pressure_loss_f32", "ffff"));
        HANDLES.put("rm_fluidfittings_orifice_loss_coefficient", handle("rm_fluidfittings_orifice_loss_coefficient", "ddd"));
        HANDLES.put("rm_fluidfittings_orifice_loss_coefficient_f32", handle("rm_fluidfittings_orifice_loss_coefficient_f32", "fff"));
        HANDLES.put("rm_fluidfittings_isa_1932_nozzle_coefficient", handle("rm_fluidfittings_isa_1932_nozzle_coefficient", "ddd"));
        HANDLES.put("rm_fluidfittings_isa_1932_nozzle_coefficient_f32", handle("rm_fluidfittings_isa_1932_nozzle_coefficient_f32", "fff"));
        HANDLES.put("rm_fluidfittings_long_radius_nozzle_coefficient", handle("rm_fluidfittings_long_radius_nozzle_coefficient", "ddd"));
        HANDLES.put("rm_fluidfittings_long_radius_nozzle_coefficient_f32", handle("rm_fluidfittings_long_radius_nozzle_coefficient_f32", "fff"));
        HANDLES.put("rm_fluidfittings_venturi_nozzle_coefficient", handle("rm_fluidfittings_venturi_nozzle_coefficient", "dd"));
        HANDLES.put("rm_fluidfittings_venturi_nozzle_coefficient_f32", handle("rm_fluidfittings_venturi_nozzle_coefficient_f32", "ff"));
        HANDLES.put("rm_fluidfittings_nozzle_expansibility", handle("rm_fluidfittings_nozzle_expansibility", "ddddd"));
        HANDLES.put("rm_fluidfittings_nozzle_expansibility_f32", handle("rm_fluidfittings_nozzle_expansibility_f32", "fffff"));
        HANDLES.put("rm_fluidfittings_orifice_coefficient", handle("rm_fluidfittings_orifice_coefficient", "dddi"));
        HANDLES.put("rm_fluidfittings_orifice_coefficient_f32", handle("rm_fluidfittings_orifice_coefficient_f32", "fffi"));
        HANDLES.put("rm_fluidfittings_mass_flow", handle("rm_fluidfittings_mass_flow", "idddddd"));
        HANDLES.put("rm_fluidfittings_mass_flow_f32", handle("rm_fluidfittings_mass_flow_f32", "iffffff"));
        HANDLES.put("rm_fluidfittings_differential_pressure", handle("rm_fluidfittings_differential_pressure", "idddddd"));
        HANDLES.put("rm_fluidfittings_differential_pressure_f32", handle("rm_fluidfittings_differential_pressure_f32", "iffffff"));
        HANDLES.put("rm_fluidfittings_contraction_beveled", handle("rm_fluidfittings_contraction_beveled", "dddd"));
        HANDLES.put("rm_fluidfittings_contraction_beveled_f32", handle("rm_fluidfittings_contraction_beveled_f32", "ffff"));
        HANDLES.put("rm_fluidfittings_diffuser_curved", handle("rm_fluidfittings_diffuser_curved", "ddd"));
        HANDLES.put("rm_fluidfittings_diffuser_curved_f32", handle("rm_fluidfittings_diffuser_curved_f32", "fff"));
        HANDLES.put("rm_fluidfittings_diffuser_pipe_reducer", handle("rm_fluidfittings_diffuser_pipe_reducer", "ddddd"));
        HANDLES.put("rm_fluidfittings_diffuser_pipe_reducer_f32", handle("rm_fluidfittings_diffuser_pipe_reducer_f32", "fffff"));
        HANDLES.put("rm_fluidfittings_entrance_beveled_orifice", handle("rm_fluidfittings_entrance_beveled_orifice", "dddd"));
        HANDLES.put("rm_fluidfittings_entrance_beveled_orifice_f32", handle("rm_fluidfittings_entrance_beveled_orifice_f32", "ffff"));
        HANDLES.put("rm_fluidfittings_orifice_quarter_circle_coefficient", handle("rm_fluidfittings_orifice_quarter_circle_coefficient", "dd"));
        HANDLES.put("rm_fluidfittings_orifice_quarter_circle_coefficient_f32", handle("rm_fluidfittings_orifice_quarter_circle_coefficient_f32", "ff"));
        HANDLES.put("rm_fluidfittings_orifice_coefficient_from_loss", handle("rm_fluidfittings_orifice_coefficient_from_loss", "ddd"));
        HANDLES.put("rm_fluidfittings_orifice_coefficient_from_loss_f32", handle("rm_fluidfittings_orifice_coefficient_from_loss_f32", "fff"));
    }

    private FluidFittings() {
    }

    // FFM is the native boundary; descriptors match the C header.
    @SuppressWarnings("restricted")
    private static MethodHandle handle(String symbol, String kinds) {
        List<MemoryLayout> layouts = new ArrayList<>();
        for (char c : kinds.toCharArray()) {
            layouts.add(c == 'i' ? ValueLayout.JAVA_INT
                    : c == 'd' ? ValueLayout.JAVA_DOUBLE : ValueLayout.JAVA_FLOAT);
        }
        layouts.add(ValueLayout.ADDRESS);
        layouts.add(ValueLayout.ADDRESS);
        MemorySegment address = Library.find(symbol);
        return LINKER.downcallHandle(address,
                FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts.toArray(new MemoryLayout[0])));
    }

    private static double call(String symbol, boolean single, Object... args) {
        MethodHandle h = HANDLES.get(symbol);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(FluidFittingsException.DETAIL_SIZE, 8);
            Object[] all = new Object[args.length + 2];
            System.arraycopy(args, 0, all, 0, args.length);
            all[args.length] = out;
            all[args.length + 1] = detail;
            int status = (int) h.invokeWithArguments(all);
            if (status != 0) {
                throw FluidFittingsException.fromDetail(status, detail);
            }
            return single ? out.get(ValueLayout.JAVA_FLOAT, 0) : out.get(ValueLayout.JAVA_DOUBLE, 0);
        } catch (FluidFittingsException e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("call of " + symbol + " failed", t);
        }
    }

    /**
     * Gives the version of the core crate.
     *
     * @return the version text
     */
    // FFM is the native boundary; descriptors match the C header.
    @SuppressWarnings("restricted")
    public static String version() {
        MethodHandle h = LINKER.downcallHandle(Library.find("rm_fluidfittings_version"),
                FunctionDescriptor.of(ValueLayout.ADDRESS));
        try {
            MemorySegment p = (MemorySegment) h.invokeExact();
            return p.reinterpret(256).getString(0);
        } catch (Throwable t) {
            throw new IllegalStateException("call of version failed", t);
        }
    }

    // FFM is the native boundary; descriptors match the C header.
    @SuppressWarnings("restricted")
    static String kindName(int status) {
        MethodHandle h = LINKER.downcallHandle(Library.find("rm_fluidfittings_error_kind_name"),
                FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT));
        try {
            MemorySegment p = (MemorySegment) h.invokeExact(status);
            return p.reinterpret(256).getString(0);
        } catch (Throwable t) {
            throw new IllegalStateException("call of error kind name failed", t);
        }
    }

    /**
     * Kv from Cv; m^3/h. In double precision.
     *
     * @param cv the argument cv of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double cvToKv(double cv) {
        return call("rm_fluidfittings_cv_to_kv", false, cv);
    }

    /**
     * Kv from Cv; m^3/h. In single precision.
     *
     * @param cv the argument cv of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float cvToKv(float cv) {
        return (float) call("rm_fluidfittings_cv_to_kv_f32", true, cv);
    }

    /**
     * Cv from Kv; US gal/min. In double precision.
     *
     * @param kv the argument kv of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double kvToCv(double kv) {
        return call("rm_fluidfittings_kv_to_cv", false, kv);
    }

    /**
     * Cv from Kv; US gal/min. In single precision.
     *
     * @param kv the argument kv of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float kvToCv(float kv) {
        return (float) call("rm_fluidfittings_kv_to_cv_f32", true, kv);
    }

    /**
     * Kv from K and the pipe diameter; m^3/h. In double precision.
     *
     * @param k the argument k of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double kToKv(double k, double d) {
        return call("rm_fluidfittings_k_to_kv", false, k, d);
    }

    /**
     * Kv from K and the pipe diameter; m^3/h. In single precision.
     *
     * @param k the argument k of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float kToKv(float k, float d) {
        return (float) call("rm_fluidfittings_k_to_kv_f32", true, k, d);
    }

    /**
     * K from Kv and the pipe diameter; dimensionless K. In double precision.
     *
     * @param kv the argument kv of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double kvToK(double kv, double d) {
        return call("rm_fluidfittings_kv_to_k", false, kv, d);
    }

    /**
     * K from Kv and the pipe diameter; dimensionless K. In single precision.
     *
     * @param kv the argument kv of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float kvToK(float kv, float d) {
        return (float) call("rm_fluidfittings_kv_to_k_f32", true, kv, d);
    }

    /**
     * Cv from K and the pipe diameter; US gal/min. In double precision.
     *
     * @param k the argument k of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double kToCv(double k, double d) {
        return call("rm_fluidfittings_k_to_cv", false, k, d);
    }

    /**
     * Cv from K and the pipe diameter; US gal/min. In single precision.
     *
     * @param k the argument k of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float kToCv(float k, float d) {
        return (float) call("rm_fluidfittings_k_to_cv_f32", true, k, d);
    }

    /**
     * K from Cv and the pipe diameter; dimensionless K. In double precision.
     *
     * @param cv the argument cv of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double cvToK(double cv, double d) {
        return call("rm_fluidfittings_cv_to_k", false, cv, d);
    }

    /**
     * K from Cv and the pipe diameter; dimensionless K. In single precision.
     *
     * @param cv the argument cv of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float cvToK(float cv, float d) {
        return (float) call("rm_fluidfittings_cv_to_k_f32", true, cv, d);
    }

    /**
     * K on a new diameter basis; dimensionless K. In double precision.
     *
     * @param k1 the argument k1 of the C function (see the page of this library)
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double changeKBasis(double k1, double d1, double d2) {
        return call("rm_fluidfittings_change_k_basis", false, k1, d1, d2);
    }

    /**
     * K on a new diameter basis; dimensionless K. In single precision.
     *
     * @param k1 the argument k1 of the C function (see the page of this library)
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float changeKBasis(float k1, float d1, float d2) {
        return (float) call("rm_fluidfittings_change_k_basis_f32", true, k1, d1, d2);
    }

    /**
     * Pressure drop from K, density and velocity; Pa. In double precision.
     *
     * @param k the argument k of the C function (see the page of this library)
     * @param rho the argument rho of the C function (see the page of this library)
     * @param v the argument v of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double pressureDrop(double k, double rho, double v) {
        return call("rm_fluidfittings_pressure_drop", false, k, rho, v);
    }

    /**
     * Pressure drop from K, density and velocity; Pa. In single precision.
     *
     * @param k the argument k of the C function (see the page of this library)
     * @param rho the argument rho of the C function (see the page of this library)
     * @param v the argument v of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float pressureDrop(float k, float rho, float v) {
        return (float) call("rm_fluidfittings_pressure_drop_f32", true, k, rho, v);
    }

    /**
     * K from pressure drop, density and velocity; dimensionless K. In double precision.
     *
     * @param dp the argument dp of the C function (see the page of this library)
     * @param rho the argument rho of the C function (see the page of this library)
     * @param v the argument v of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double kFromPressureDrop(double dp, double rho, double v) {
        return call("rm_fluidfittings_k_from_pressure_drop", false, dp, rho, v);
    }

    /**
     * K from pressure drop, density and velocity; dimensionless K. In single precision.
     *
     * @param dp the argument dp of the C function (see the page of this library)
     * @param rho the argument rho of the C function (see the page of this library)
     * @param v the argument v of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float kFromPressureDrop(float dp, float rho, float v) {
        return (float) call("rm_fluidfittings_k_from_pressure_drop_f32", true, dp, rho, v);
    }

    /**
     * K of a sudden expansion from inlet and outlet diameters; dimensionless K. In double precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double expansionSudden(double d1, double d2) {
        return call("rm_fluidfittings_expansion_sudden", false, d1, d2);
    }

    /**
     * K of a sudden expansion from inlet and outlet diameters; dimensionless K. In single precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float expansionSudden(float d1, float d2) {
        return (float) call("rm_fluidfittings_expansion_sudden_f32", true, d1, d2);
    }

    /**
     * K of a sharp entrance; dimensionless K. In double precision.
     *
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double entranceSharp() {
        return call("rm_fluidfittings_entrance_sharp", false);
    }

    /**
     * K of a sharp entrance; dimensionless K. In single precision.
     *
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float entranceSharpF32() {
        return (float) call("rm_fluidfittings_entrance_sharp_f32", true);
    }

    /**
     * K of a normal exit; dimensionless K. In double precision.
     *
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double exitNormal() {
        return call("rm_fluidfittings_exit_normal", false);
    }

    /**
     * K of a normal exit; dimensionless K. In single precision.
     *
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float exitNormalF32() {
        return (float) call("rm_fluidfittings_exit_normal_f32", true);
    }

    /**
     * K of a rounded entrance; dimensionless K. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param rc the argument rc of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double entranceRounded(double d, double rc) {
        return call("rm_fluidfittings_entrance_rounded", false, d, rc);
    }

    /**
     * K of a rounded entrance; dimensionless K. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param rc the argument rc of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float entranceRounded(float d, float rc) {
        return (float) call("rm_fluidfittings_entrance_rounded_f32", true, d, rc);
    }

    /**
     * K of an angled entrance; dimensionless K. The angle is in degrees. In double precision.
     *
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double entranceAngled(double angle) {
        return call("rm_fluidfittings_entrance_angled", false, angle);
    }

    /**
     * K of an angled entrance; dimensionless K. The angle is in degrees. In single precision.
     *
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float entranceAngled(float angle) {
        return (float) call("rm_fluidfittings_entrance_angled_f32", true, angle);
    }

    /**
     * K of a beveled entrance; dimensionless K. The angle is in degrees. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double entranceBeveled(double d, double l, double angle) {
        return call("rm_fluidfittings_entrance_beveled", false, d, l, angle);
    }

    /**
     * K of a beveled entrance; dimensionless K. The angle is in degrees. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float entranceBeveled(float d, float l, float angle) {
        return (float) call("rm_fluidfittings_entrance_beveled_f32", true, d, l, angle);
    }

    /**
     * K of an entrance with a protruding pipe; dimensionless K. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param t the argument t of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double entranceDistance(double d, double t) {
        return call("rm_fluidfittings_entrance_distance", false, d, t);
    }

    /**
     * K of an entrance with a protruding pipe; dimensionless K. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param t the argument t of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float entranceDistance(float d, float t) {
        return (float) call("rm_fluidfittings_entrance_distance_f32", true, d, t);
    }

    /**
     * K of a sudden contraction; dimensionless K. In double precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double contractionSudden(double d1, double d2) {
        return call("rm_fluidfittings_contraction_sudden", false, d1, d2);
    }

    /**
     * K of a sudden contraction; dimensionless K. In single precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float contractionSudden(float d1, float d2) {
        return (float) call("rm_fluidfittings_contraction_sudden_f32", true, d1, d2);
    }

    /**
     * K of a rounded contraction; dimensionless K. In double precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param rc the argument rc of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double contractionRounded(double d1, double d2, double rc) {
        return call("rm_fluidfittings_contraction_rounded", false, d1, d2, rc);
    }

    /**
     * K of a rounded contraction; dimensionless K. In single precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param rc the argument rc of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float contractionRounded(float d1, float d2, float rc) {
        return (float) call("rm_fluidfittings_contraction_rounded_f32", true, d1, d2, rc);
    }

    /**
     * K of a conical contraction; dimensionless K. The angle is in degrees. In double precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @param fd the argument fd of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double contractionConical(double d1, double d2, double angle, double fd) {
        return call("rm_fluidfittings_contraction_conical", false, d1, d2, angle, fd);
    }

    /**
     * K of a conical contraction; dimensionless K. The angle is in degrees. In single precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @param fd the argument fd of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float contractionConical(float d1, float d2, float angle, float fd) {
        return (float) call("rm_fluidfittings_contraction_conical_f32", true, d1, d2, angle, fd);
    }

    /**
     * K of a conical diffuser; dimensionless K. The angle is in degrees. In double precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @param fd the argument fd of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double diffuserConical(double d1, double d2, double angle, double fd) {
        return call("rm_fluidfittings_diffuser_conical", false, d1, d2, angle, fd);
    }

    /**
     * K of a conical diffuser; dimensionless K. The angle is in degrees. In single precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @param fd the argument fd of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float diffuserConical(float d1, float d2, float angle, float fd) {
        return (float) call("rm_fluidfittings_diffuser_conical_f32", true, d1, d2, angle, fd);
    }

    /**
     * K of a rounded bend; dimensionless K. The angle is in degrees. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param rc the argument rc of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @param fd the argument fd of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double bendRounded(double d, double rc, double angle, double fd) {
        return call("rm_fluidfittings_bend_rounded", false, d, rc, angle, fd);
    }

    /**
     * K of a rounded bend; dimensionless K. The angle is in degrees. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param rc the argument rc of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @param fd the argument fd of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float bendRounded(float d, float rc, float angle, float fd) {
        return (float) call("rm_fluidfittings_bend_rounded_f32", true, d, rc, angle, fd);
    }

    /**
     * K of a miter bend; dimensionless K. The angle is in degrees. In double precision.
     *
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double bendMiter(double angle) {
        return call("rm_fluidfittings_bend_miter", false, angle);
    }

    /**
     * K of a miter bend; dimensionless K. The angle is in degrees. In single precision.
     *
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float bendMiter(float angle) {
        return (float) call("rm_fluidfittings_bend_miter_f32", true, angle);
    }

    /**
     * Expansibility of an orifice plate; dimensionless epsilon. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param p1 the argument p1 of the C function (see the page of this library)
     * @param p2 the argument p2 of the C function (see the page of this library)
     * @param kappa the argument kappa of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double orificeExpansibility(double d, double dO, double p1, double p2, double kappa) {
        return call("rm_fluidfittings_orifice_expansibility", false, d, dO, p1, p2, kappa);
    }

    /**
     * Expansibility of an orifice plate; dimensionless epsilon. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param p1 the argument p1 of the C function (see the page of this library)
     * @param p2 the argument p2 of the C function (see the page of this library)
     * @param kappa the argument kappa of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float orificeExpansibility(float d, float dO, float p1, float p2, float kappa) {
        return (float) call("rm_fluidfittings_orifice_expansibility_f32", true, d, dO, p1, p2, kappa);
    }

    /**
     * Permanent pressure loss of an orifice plate; Pa. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param c the argument c of the C function (see the page of this library)
     * @param dp the argument dp of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double orificePressureLoss(double d, double dO, double c, double dp) {
        return call("rm_fluidfittings_orifice_pressure_loss", false, d, dO, c, dp);
    }

    /**
     * Permanent pressure loss of an orifice plate; Pa. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param c the argument c of the C function (see the page of this library)
     * @param dp the argument dp of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float orificePressureLoss(float d, float dO, float c, float dp) {
        return (float) call("rm_fluidfittings_orifice_pressure_loss_f32", true, d, dO, c, dp);
    }

    /**
     * Loss coefficient of an orifice plate; dimensionless K. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param c the argument c of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double orificeLossCoefficient(double d, double dO, double c) {
        return call("rm_fluidfittings_orifice_loss_coefficient", false, d, dO, c);
    }

    /**
     * Loss coefficient of an orifice plate; dimensionless K. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param c the argument c of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float orificeLossCoefficient(float d, float dO, float c) {
        return (float) call("rm_fluidfittings_orifice_loss_coefficient_f32", true, d, dO, c);
    }

    /**
     * Discharge coefficient of an ISA 1932 nozzle; dimensionless C. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param reD the argument re_d of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double isa1932NozzleCoefficient(double d, double dO, double reD) {
        return call("rm_fluidfittings_isa_1932_nozzle_coefficient", false, d, dO, reD);
    }

    /**
     * Discharge coefficient of an ISA 1932 nozzle; dimensionless C. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param reD the argument re_d of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float isa1932NozzleCoefficient(float d, float dO, float reD) {
        return (float) call("rm_fluidfittings_isa_1932_nozzle_coefficient_f32", true, d, dO, reD);
    }

    /**
     * Discharge coefficient of a long radius nozzle; dimensionless C. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param reD the argument re_d of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double longRadiusNozzleCoefficient(double d, double dO, double reD) {
        return call("rm_fluidfittings_long_radius_nozzle_coefficient", false, d, dO, reD);
    }

    /**
     * Discharge coefficient of a long radius nozzle; dimensionless C. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param reD the argument re_d of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float longRadiusNozzleCoefficient(float d, float dO, float reD) {
        return (float) call("rm_fluidfittings_long_radius_nozzle_coefficient_f32", true, d, dO, reD);
    }

    /**
     * Discharge coefficient of a venturi nozzle; dimensionless C. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double venturiNozzleCoefficient(double d, double dO) {
        return call("rm_fluidfittings_venturi_nozzle_coefficient", false, d, dO);
    }

    /**
     * Discharge coefficient of a venturi nozzle; dimensionless C. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float venturiNozzleCoefficient(float d, float dO) {
        return (float) call("rm_fluidfittings_venturi_nozzle_coefficient_f32", true, d, dO);
    }

    /**
     * Expansibility of a nozzle; dimensionless epsilon. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param p1 the argument p1 of the C function (see the page of this library)
     * @param p2 the argument p2 of the C function (see the page of this library)
     * @param kappa the argument kappa of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double nozzleExpansibility(double d, double dO, double p1, double p2, double kappa) {
        return call("rm_fluidfittings_nozzle_expansibility", false, d, dO, p1, p2, kappa);
    }

    /**
     * Expansibility of a nozzle; dimensionless epsilon. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param p1 the argument p1 of the C function (see the page of this library)
     * @param p2 the argument p2 of the C function (see the page of this library)
     * @param kappa the argument kappa of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float nozzleExpansibility(float d, float dO, float p1, float p2, float kappa) {
        return (float) call("rm_fluidfittings_nozzle_expansibility_f32", true, d, dO, p1, p2, kappa);
    }

    /**
     * Discharge coefficient of an orifice plate; dimensionless C. taps is 0 (corner), 1 (flange) or 2 (D and D/2). In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param reD the argument re_d of the C function (see the page of this library)
     * @param taps the argument taps of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double orificeCoefficient(double d, double dO, double reD, Taps taps) {
        return call("rm_fluidfittings_orifice_coefficient", false, d, dO, reD, taps.code());
    }

    /**
     * Discharge coefficient of an orifice plate; dimensionless C. taps is 0 (corner), 1 (flange) or 2 (D and D/2). In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param reD the argument re_d of the C function (see the page of this library)
     * @param taps the argument taps of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float orificeCoefficient(float d, float dO, float reD, Taps taps) {
        return (float) call("rm_fluidfittings_orifice_coefficient_f32", true, d, dO, reD, taps.code());
    }

    /**
     * Mass flow of a meter from the pressure difference; kg/s. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). In double precision.
     *
     * @param meter the argument meter of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param dp the argument dp of the C function (see the page of this library)
     * @param rho the argument rho of the C function (see the page of this library)
     * @param mu the argument mu of the C function (see the page of this library)
     * @param epsilon the argument epsilon of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double massFlow(Meter meter, double d, double dO, double dp, double rho, double mu, double epsilon) {
        return call("rm_fluidfittings_mass_flow", false, meter.code(), d, dO, dp, rho, mu, epsilon);
    }

    /**
     * Mass flow of a meter from the pressure difference; kg/s. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). In single precision.
     *
     * @param meter the argument meter of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param dp the argument dp of the C function (see the page of this library)
     * @param rho the argument rho of the C function (see the page of this library)
     * @param mu the argument mu of the C function (see the page of this library)
     * @param epsilon the argument epsilon of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float massFlow(Meter meter, float d, float dO, float dp, float rho, float mu, float epsilon) {
        return (float) call("rm_fluidfittings_mass_flow_f32", true, meter.code(), d, dO, dp, rho, mu, epsilon);
    }

    /**
     * Pressure difference of a meter from the mass flow; Pa. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). In double precision.
     *
     * @param meter the argument meter of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param qm the argument qm of the C function (see the page of this library)
     * @param rho the argument rho of the C function (see the page of this library)
     * @param mu the argument mu of the C function (see the page of this library)
     * @param epsilon the argument epsilon of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double differentialPressure(Meter meter, double d, double dO, double qm, double rho, double mu, double epsilon) {
        return call("rm_fluidfittings_differential_pressure", false, meter.code(), d, dO, qm, rho, mu, epsilon);
    }

    /**
     * Pressure difference of a meter from the mass flow; Pa. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). In single precision.
     *
     * @param meter the argument meter of the C function (see the page of this library)
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param qm the argument qm of the C function (see the page of this library)
     * @param rho the argument rho of the C function (see the page of this library)
     * @param mu the argument mu of the C function (see the page of this library)
     * @param epsilon the argument epsilon of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float differentialPressure(Meter meter, float d, float dO, float qm, float rho, float mu, float epsilon) {
        return (float) call("rm_fluidfittings_differential_pressure_f32", true, meter.code(), d, dO, qm, rho, mu, epsilon);
    }

    /**
     * K of contraction beveled; dimensionless K. In double precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double contractionBeveled(double d1, double d2, double l, double angle) {
        return call("rm_fluidfittings_contraction_beveled", false, d1, d2, l, angle);
    }

    /**
     * K of contraction beveled; dimensionless K. In single precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float contractionBeveled(float d1, float d2, float l, float angle) {
        return (float) call("rm_fluidfittings_contraction_beveled_f32", true, d1, d2, l, angle);
    }

    /**
     * K of diffuser curved; dimensionless K. In double precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double diffuserCurved(double d1, double d2, double l) {
        return call("rm_fluidfittings_diffuser_curved", false, d1, d2, l);
    }

    /**
     * K of diffuser curved; dimensionless K. In single precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float diffuserCurved(float d1, float d2, float l) {
        return (float) call("rm_fluidfittings_diffuser_curved_f32", true, d1, d2, l);
    }

    /**
     * K of diffuser pipe reducer; dimensionless K. In double precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @param fd1 the argument fd1 of the C function (see the page of this library)
     * @param fd2 the argument fd2 of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double diffuserPipeReducer(double d1, double d2, double l, double fd1, double fd2) {
        return call("rm_fluidfittings_diffuser_pipe_reducer", false, d1, d2, l, fd1, fd2);
    }

    /**
     * K of diffuser pipe reducer; dimensionless K. In single precision.
     *
     * @param d1 the argument d1 of the C function (see the page of this library)
     * @param d2 the argument d2 of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @param fd1 the argument fd1 of the C function (see the page of this library)
     * @param fd2 the argument fd2 of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float diffuserPipeReducer(float d1, float d2, float l, float fd1, float fd2) {
        return (float) call("rm_fluidfittings_diffuser_pipe_reducer_f32", true, d1, d2, l, fd1, fd2);
    }

    /**
     * K of entrance beveled orifice; dimensionless K. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double entranceBeveledOrifice(double d, double dO, double l, double angle) {
        return call("rm_fluidfittings_entrance_beveled_orifice", false, d, dO, l, angle);
    }

    /**
     * K of entrance beveled orifice; dimensionless K. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param l the argument l of the C function (see the page of this library)
     * @param angle the argument angle of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float entranceBeveledOrifice(float d, float dO, float l, float angle) {
        return (float) call("rm_fluidfittings_entrance_beveled_orifice_f32", true, d, dO, l, angle);
    }

    /**
     * Discharge coefficient of a quarter-circle orifice; dimensionless C. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double orificeQuarterCircleCoefficient(double d, double dO) {
        return call("rm_fluidfittings_orifice_quarter_circle_coefficient", false, d, dO);
    }

    /**
     * Discharge coefficient of a quarter-circle orifice; dimensionless C. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float orificeQuarterCircleCoefficient(float d, float dO) {
        return (float) call("rm_fluidfittings_orifice_quarter_circle_coefficient_f32", true, d, dO);
    }

    /**
     * Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. In double precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param k the argument k of the C function (see the page of this library)
     * @return the result as double
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static double orificeCoefficientFromLoss(double d, double dO, double k) {
        return call("rm_fluidfittings_orifice_coefficient_from_loss", false, d, dO, k);
    }

    /**
     * Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. In single precision.
     *
     * @param d the argument d of the C function (see the page of this library)
     * @param dO the argument d_o of the C function (see the page of this library)
     * @param k the argument k of the C function (see the page of this library)
     * @return the result as float
     * @throws FluidFittingsException when the C library rejects the input or gives no value
     */
    public static float orificeCoefficientFromLoss(float d, float dO, float k) {
        return (float) call("rm_fluidfittings_orifice_coefficient_from_loss_f32", true, d, dO, k);
    }


    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param cv the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult cvToKv(Measured cv) {
        return Uncertain.cvToKvPropagate(Uncertain.values(cv), Uncertain.deviations(cv), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param kv the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kvToCv(Measured kv) {
        return Uncertain.kvToCvPropagate(Uncertain.values(kv), Uncertain.deviations(kv), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param k the measured input
     * @param d the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kToKv(Measured k, Measured d) {
        return Uncertain.kToKvPropagate(Uncertain.values(k, d), Uncertain.deviations(k, d), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param kv the measured input
     * @param d the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kvToK(Measured kv, Measured d) {
        return Uncertain.kvToKPropagate(Uncertain.values(kv, d), Uncertain.deviations(kv, d), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param k the measured input
     * @param d the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kToCv(Measured k, Measured d) {
        return Uncertain.kToCvPropagate(Uncertain.values(k, d), Uncertain.deviations(k, d), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param cv the measured input
     * @param d the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult cvToK(Measured cv, Measured d) {
        return Uncertain.cvToKPropagate(Uncertain.values(cv, d), Uncertain.deviations(cv, d), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param k1 the measured input
     * @param d1 the measured input
     * @param d2 the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult changeKBasis(Measured k1, Measured d1, Measured d2) {
        return Uncertain.changeKBasisPropagate(Uncertain.values(k1, d1, d2), Uncertain.deviations(k1, d1, d2), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param k the measured input
     * @param rho the measured input
     * @param v the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult pressureDrop(Measured k, Measured rho, Measured v) {
        return Uncertain.pressureDropPropagate(Uncertain.values(k, rho, v), Uncertain.deviations(k, rho, v), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param dp the measured input
     * @param rho the measured input
     * @param v the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult kFromPressureDrop(Measured dp, Measured rho, Measured v) {
        return Uncertain.kFromPressureDropPropagate(Uncertain.values(dp, rho, v), Uncertain.deviations(dp, rho, v), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d1 the measured input
     * @param d2 the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult expansionSudden(Measured d1, Measured d2) {
        return Uncertain.expansionSuddenPropagate(Uncertain.values(d1, d2), Uncertain.deviations(d1, d2), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param rc the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceRounded(Measured d, Measured rc) {
        return Uncertain.entranceRoundedPropagate(Uncertain.values(d, rc), Uncertain.deviations(d, rc), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param angle the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceAngled(Measured angle) {
        return Uncertain.entranceAngledPropagate(Uncertain.values(angle), Uncertain.deviations(angle), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param l the measured input
     * @param angle the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceBeveled(Measured d, Measured l, Measured angle) {
        return Uncertain.entranceBeveledPropagate(Uncertain.values(d, l, angle), Uncertain.deviations(d, l, angle), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param t the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceDistance(Measured d, Measured t) {
        return Uncertain.entranceDistancePropagate(Uncertain.values(d, t), Uncertain.deviations(d, t), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d1 the measured input
     * @param d2 the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult contractionSudden(Measured d1, Measured d2) {
        return Uncertain.contractionSuddenPropagate(Uncertain.values(d1, d2), Uncertain.deviations(d1, d2), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d1 the measured input
     * @param d2 the measured input
     * @param rc the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult contractionRounded(Measured d1, Measured d2, Measured rc) {
        return Uncertain.contractionRoundedPropagate(Uncertain.values(d1, d2, rc), Uncertain.deviations(d1, d2, rc), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d1 the measured input
     * @param d2 the measured input
     * @param angle the measured input
     * @param fd the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult contractionConical(Measured d1, Measured d2, Measured angle, Measured fd) {
        return Uncertain.contractionConicalPropagate(Uncertain.values(d1, d2, angle, fd), Uncertain.deviations(d1, d2, angle, fd), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d1 the measured input
     * @param d2 the measured input
     * @param angle the measured input
     * @param fd the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult diffuserConical(Measured d1, Measured d2, Measured angle, Measured fd) {
        return Uncertain.diffuserConicalPropagate(Uncertain.values(d1, d2, angle, fd), Uncertain.deviations(d1, d2, angle, fd), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param rc the measured input
     * @param angle the measured input
     * @param fd the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult bendRounded(Measured d, Measured rc, Measured angle, Measured fd) {
        return Uncertain.bendRoundedPropagate(Uncertain.values(d, rc, angle, fd), Uncertain.deviations(d, rc, angle, fd), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param angle the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult bendMiter(Measured angle) {
        return Uncertain.bendMiterPropagate(Uncertain.values(angle), Uncertain.deviations(angle), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param p1 the measured input
     * @param p2 the measured input
     * @param kappa the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeExpansibility(Measured d, Measured dO, Measured p1, Measured p2, Measured kappa) {
        return Uncertain.orificeExpansibilityPropagate(Uncertain.values(d, dO, p1, p2, kappa), Uncertain.deviations(d, dO, p1, p2, kappa), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param c the measured input
     * @param dp the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificePressureLoss(Measured d, Measured dO, Measured c, Measured dp) {
        return Uncertain.orificePressureLossPropagate(Uncertain.values(d, dO, c, dp), Uncertain.deviations(d, dO, c, dp), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param c the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeLossCoefficient(Measured d, Measured dO, Measured c) {
        return Uncertain.orificeLossCoefficientPropagate(Uncertain.values(d, dO, c), Uncertain.deviations(d, dO, c), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param reD the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult isa1932NozzleCoefficient(Measured d, Measured dO, Measured reD) {
        return Uncertain.isa1932NozzleCoefficientPropagate(Uncertain.values(d, dO, reD), Uncertain.deviations(d, dO, reD), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param reD the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult longRadiusNozzleCoefficient(Measured d, Measured dO, Measured reD) {
        return Uncertain.longRadiusNozzleCoefficientPropagate(Uncertain.values(d, dO, reD), Uncertain.deviations(d, dO, reD), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult venturiNozzleCoefficient(Measured d, Measured dO) {
        return Uncertain.venturiNozzleCoefficientPropagate(Uncertain.values(d, dO), Uncertain.deviations(d, dO), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param p1 the measured input
     * @param p2 the measured input
     * @param kappa the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult nozzleExpansibility(Measured d, Measured dO, Measured p1, Measured p2, Measured kappa) {
        return Uncertain.nozzleExpansibilityPropagate(Uncertain.values(d, dO, p1, p2, kappa), Uncertain.deviations(d, dO, p1, p2, kappa), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param reD the measured input
     * @param taps the fixed taps
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeCoefficient(Measured d, Measured dO, Measured reD, Taps taps) {
        return Uncertain.orificeCoefficientPropagate(Uncertain.values(d, dO, reD), Uncertain.deviations(d, dO, reD), taps, null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param dp the measured input
     * @param rho the measured input
     * @param mu the measured input
     * @param epsilon the measured input
     * @param meter the fixed meter
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult massFlow(Meter meter, Measured d, Measured dO, Measured dp, Measured rho, Measured mu, Measured epsilon) {
        return Uncertain.massFlowPropagate(meter, Uncertain.values(d, dO, dp, rho, mu, epsilon), Uncertain.deviations(d, dO, dp, rho, mu, epsilon), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param qm the measured input
     * @param rho the measured input
     * @param mu the measured input
     * @param epsilon the measured input
     * @param meter the fixed meter
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult differentialPressure(Meter meter, Measured d, Measured dO, Measured qm, Measured rho, Measured mu, Measured epsilon) {
        return Uncertain.differentialPressurePropagate(meter, Uncertain.values(d, dO, qm, rho, mu, epsilon), Uncertain.deviations(d, dO, qm, rho, mu, epsilon), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d1 the measured input
     * @param d2 the measured input
     * @param l the measured input
     * @param angle the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult contractionBeveled(Measured d1, Measured d2, Measured l, Measured angle) {
        return Uncertain.contractionBeveledPropagate(Uncertain.values(d1, d2, l, angle), Uncertain.deviations(d1, d2, l, angle), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d1 the measured input
     * @param d2 the measured input
     * @param l the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult diffuserCurved(Measured d1, Measured d2, Measured l) {
        return Uncertain.diffuserCurvedPropagate(Uncertain.values(d1, d2, l), Uncertain.deviations(d1, d2, l), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d1 the measured input
     * @param d2 the measured input
     * @param l the measured input
     * @param fd1 the measured input
     * @param fd2 the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult diffuserPipeReducer(Measured d1, Measured d2, Measured l, Measured fd1, Measured fd2) {
        return Uncertain.diffuserPipeReducerPropagate(Uncertain.values(d1, d2, l, fd1, fd2), Uncertain.deviations(d1, d2, l, fd1, fd2), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param l the measured input
     * @param angle the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult entranceBeveledOrifice(Measured d, Measured dO, Measured l, Measured angle) {
        return Uncertain.entranceBeveledOrificePropagate(Uncertain.values(d, dO, l, angle), Uncertain.deviations(d, dO, l, angle), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeQuarterCircleCoefficient(Measured d, Measured dO) {
        return Uncertain.orificeQuarterCircleCoefficientPropagate(Uncertain.values(d, dO), Uncertain.deviations(d, dO), null);
    }

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @param d the measured input
     * @param dO the measured input
     * @param k the measured input
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidFittingsException when the C library rejects the input
     */
    public static MeasuredResult orificeCoefficientFromLoss(Measured d, Measured dO, Measured k) {
        return Uncertain.orificeCoefficientFromLossPropagate(Uncertain.values(d, dO, k), Uncertain.deviations(d, dO, k), null);
    }
}
