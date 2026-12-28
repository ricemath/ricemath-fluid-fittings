// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.fluidfittings.kotlin

import com.ricemath.fluidfittings.FluidFittings as JavaFluidFittings

/** Loss coefficients, flow meters and valve ratings for pipe fittings. */
object FluidFittings {
    /**
     * Gives the version of the core crate.
     *
     * @@return the version text
     */
    fun version(): String =
        JavaFluidFittings.version()

    /**
     * Kv from Cv; m^3/h. In double precision.
     *
     * @@param cv the argument cv of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun cvToKv(cv: Double): Double =
        JavaFluidFittings.cvToKv(cv)

    /**
     * Kv from Cv; m^3/h. In single precision.
     *
     * @@param cv the argument cv of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun cvToKv(cv: Float): Float =
        JavaFluidFittings.cvToKv(cv)

    /**
     * Cv from Kv; US gal/min. In double precision.
     *
     * @@param kv the argument kv of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kvToCv(kv: Double): Double =
        JavaFluidFittings.kvToCv(kv)

    /**
     * Cv from Kv; US gal/min. In single precision.
     *
     * @@param kv the argument kv of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kvToCv(kv: Float): Float =
        JavaFluidFittings.kvToCv(kv)

    /**
     * Kv from K and the pipe diameter; m^3/h. In double precision.
     *
     * @@param k the argument k of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kToKv(k: Double, d: Double): Double =
        JavaFluidFittings.kToKv(k, d)

    /**
     * Kv from K and the pipe diameter; m^3/h. In single precision.
     *
     * @@param k the argument k of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kToKv(k: Float, d: Float): Float =
        JavaFluidFittings.kToKv(k, d)

    /**
     * K from Kv and the pipe diameter; dimensionless K. In double precision.
     *
     * @@param kv the argument kv of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kvToK(kv: Double, d: Double): Double =
        JavaFluidFittings.kvToK(kv, d)

    /**
     * K from Kv and the pipe diameter; dimensionless K. In single precision.
     *
     * @@param kv the argument kv of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kvToK(kv: Float, d: Float): Float =
        JavaFluidFittings.kvToK(kv, d)

    /**
     * Cv from K and the pipe diameter; US gal/min. In double precision.
     *
     * @@param k the argument k of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kToCv(k: Double, d: Double): Double =
        JavaFluidFittings.kToCv(k, d)

    /**
     * Cv from K and the pipe diameter; US gal/min. In single precision.
     *
     * @@param k the argument k of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kToCv(k: Float, d: Float): Float =
        JavaFluidFittings.kToCv(k, d)

    /**
     * K from Cv and the pipe diameter; dimensionless K. In double precision.
     *
     * @@param cv the argument cv of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun cvToK(cv: Double, d: Double): Double =
        JavaFluidFittings.cvToK(cv, d)

    /**
     * K from Cv and the pipe diameter; dimensionless K. In single precision.
     *
     * @@param cv the argument cv of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun cvToK(cv: Float, d: Float): Float =
        JavaFluidFittings.cvToK(cv, d)

    /**
     * K on a new diameter basis; dimensionless K. In double precision.
     *
     * @@param k1 the argument k1 of the C function (see the page of this library)
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun changeKBasis(k1: Double, d1: Double, d2: Double): Double =
        JavaFluidFittings.changeKBasis(k1, d1, d2)

    /**
     * K on a new diameter basis; dimensionless K. In single precision.
     *
     * @@param k1 the argument k1 of the C function (see the page of this library)
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun changeKBasis(k1: Float, d1: Float, d2: Float): Float =
        JavaFluidFittings.changeKBasis(k1, d1, d2)

    /**
     * Pressure drop from K, density and velocity; Pa. In double precision.
     *
     * @@param k the argument k of the C function (see the page of this library)
     * @@param rho the argument rho of the C function (see the page of this library)
     * @@param v the argument v of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun pressureDrop(k: Double, rho: Double, v: Double): Double =
        JavaFluidFittings.pressureDrop(k, rho, v)

    /**
     * Pressure drop from K, density and velocity; Pa. In single precision.
     *
     * @@param k the argument k of the C function (see the page of this library)
     * @@param rho the argument rho of the C function (see the page of this library)
     * @@param v the argument v of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun pressureDrop(k: Float, rho: Float, v: Float): Float =
        JavaFluidFittings.pressureDrop(k, rho, v)

    /**
     * K from pressure drop, density and velocity; dimensionless K. In double precision.
     *
     * @@param dp the argument dp of the C function (see the page of this library)
     * @@param rho the argument rho of the C function (see the page of this library)
     * @@param v the argument v of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kFromPressureDrop(dp: Double, rho: Double, v: Double): Double =
        JavaFluidFittings.kFromPressureDrop(dp, rho, v)

    /**
     * K from pressure drop, density and velocity; dimensionless K. In single precision.
     *
     * @@param dp the argument dp of the C function (see the page of this library)
     * @@param rho the argument rho of the C function (see the page of this library)
     * @@param v the argument v of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun kFromPressureDrop(dp: Float, rho: Float, v: Float): Float =
        JavaFluidFittings.kFromPressureDrop(dp, rho, v)

    /**
     * K of a sudden expansion from inlet and outlet diameters; dimensionless K. In double precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun expansionSudden(d1: Double, d2: Double): Double =
        JavaFluidFittings.expansionSudden(d1, d2)

    /**
     * K of a sudden expansion from inlet and outlet diameters; dimensionless K. In single precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun expansionSudden(d1: Float, d2: Float): Float =
        JavaFluidFittings.expansionSudden(d1, d2)

    /**
     * K of a sharp entrance; dimensionless K. In double precision.
     *
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceSharp(): Double =
        JavaFluidFittings.entranceSharp()

    /**
     * K of a sharp entrance; dimensionless K. In single precision.
     *
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceSharpF32(): Float =
        JavaFluidFittings.entranceSharpF32()

    /**
     * K of a normal exit; dimensionless K. In double precision.
     *
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun exitNormal(): Double =
        JavaFluidFittings.exitNormal()

    /**
     * K of a normal exit; dimensionless K. In single precision.
     *
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun exitNormalF32(): Float =
        JavaFluidFittings.exitNormalF32()

    /**
     * K of a rounded entrance; dimensionless K. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param rc the argument rc of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceRounded(d: Double, rc: Double): Double =
        JavaFluidFittings.entranceRounded(d, rc)

    /**
     * K of a rounded entrance; dimensionless K. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param rc the argument rc of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceRounded(d: Float, rc: Float): Float =
        JavaFluidFittings.entranceRounded(d, rc)

    /**
     * K of an angled entrance; dimensionless K. The angle is in degrees. In double precision.
     *
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceAngled(angle: Double): Double =
        JavaFluidFittings.entranceAngled(angle)

    /**
     * K of an angled entrance; dimensionless K. The angle is in degrees. In single precision.
     *
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceAngled(angle: Float): Float =
        JavaFluidFittings.entranceAngled(angle)

    /**
     * K of a beveled entrance; dimensionless K. The angle is in degrees. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceBeveled(d: Double, l: Double, angle: Double): Double =
        JavaFluidFittings.entranceBeveled(d, l, angle)

    /**
     * K of a beveled entrance; dimensionless K. The angle is in degrees. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceBeveled(d: Float, l: Float, angle: Float): Float =
        JavaFluidFittings.entranceBeveled(d, l, angle)

    /**
     * K of an entrance with a protruding pipe; dimensionless K. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param t the argument t of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceDistance(d: Double, t: Double): Double =
        JavaFluidFittings.entranceDistance(d, t)

    /**
     * K of an entrance with a protruding pipe; dimensionless K. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param t the argument t of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceDistance(d: Float, t: Float): Float =
        JavaFluidFittings.entranceDistance(d, t)

    /**
     * K of a sudden contraction; dimensionless K. In double precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun contractionSudden(d1: Double, d2: Double): Double =
        JavaFluidFittings.contractionSudden(d1, d2)

    /**
     * K of a sudden contraction; dimensionless K. In single precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun contractionSudden(d1: Float, d2: Float): Float =
        JavaFluidFittings.contractionSudden(d1, d2)

    /**
     * K of a rounded contraction; dimensionless K. In double precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param rc the argument rc of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun contractionRounded(d1: Double, d2: Double, rc: Double): Double =
        JavaFluidFittings.contractionRounded(d1, d2, rc)

    /**
     * K of a rounded contraction; dimensionless K. In single precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param rc the argument rc of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun contractionRounded(d1: Float, d2: Float, rc: Float): Float =
        JavaFluidFittings.contractionRounded(d1, d2, rc)

    /**
     * K of a conical contraction; dimensionless K. The angle is in degrees. In double precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@param fd the argument fd of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun contractionConical(d1: Double, d2: Double, angle: Double, fd: Double): Double =
        JavaFluidFittings.contractionConical(d1, d2, angle, fd)

    /**
     * K of a conical contraction; dimensionless K. The angle is in degrees. In single precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@param fd the argument fd of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun contractionConical(d1: Float, d2: Float, angle: Float, fd: Float): Float =
        JavaFluidFittings.contractionConical(d1, d2, angle, fd)

    /**
     * K of a conical diffuser; dimensionless K. The angle is in degrees. In double precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@param fd the argument fd of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun diffuserConical(d1: Double, d2: Double, angle: Double, fd: Double): Double =
        JavaFluidFittings.diffuserConical(d1, d2, angle, fd)

    /**
     * K of a conical diffuser; dimensionless K. The angle is in degrees. In single precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@param fd the argument fd of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun diffuserConical(d1: Float, d2: Float, angle: Float, fd: Float): Float =
        JavaFluidFittings.diffuserConical(d1, d2, angle, fd)

    /**
     * K of a rounded bend; dimensionless K. The angle is in degrees. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param rc the argument rc of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@param fd the argument fd of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun bendRounded(d: Double, rc: Double, angle: Double, fd: Double): Double =
        JavaFluidFittings.bendRounded(d, rc, angle, fd)

    /**
     * K of a rounded bend; dimensionless K. The angle is in degrees. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param rc the argument rc of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@param fd the argument fd of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun bendRounded(d: Float, rc: Float, angle: Float, fd: Float): Float =
        JavaFluidFittings.bendRounded(d, rc, angle, fd)

    /**
     * K of a miter bend; dimensionless K. The angle is in degrees. In double precision.
     *
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun bendMiter(angle: Double): Double =
        JavaFluidFittings.bendMiter(angle)

    /**
     * K of a miter bend; dimensionless K. The angle is in degrees. In single precision.
     *
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun bendMiter(angle: Float): Float =
        JavaFluidFittings.bendMiter(angle)

    /**
     * Expansibility of an orifice plate; dimensionless epsilon. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param p1 the argument p1 of the C function (see the page of this library)
     * @@param p2 the argument p2 of the C function (see the page of this library)
     * @@param kappa the argument kappa of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeExpansibility(d: Double, dO: Double, p1: Double, p2: Double, kappa: Double): Double =
        JavaFluidFittings.orificeExpansibility(d, dO, p1, p2, kappa)

    /**
     * Expansibility of an orifice plate; dimensionless epsilon. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param p1 the argument p1 of the C function (see the page of this library)
     * @@param p2 the argument p2 of the C function (see the page of this library)
     * @@param kappa the argument kappa of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeExpansibility(d: Float, dO: Float, p1: Float, p2: Float, kappa: Float): Float =
        JavaFluidFittings.orificeExpansibility(d, dO, p1, p2, kappa)

    /**
     * Permanent pressure loss of an orifice plate; Pa. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param c the argument c of the C function (see the page of this library)
     * @@param dp the argument dp of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificePressureLoss(d: Double, dO: Double, c: Double, dp: Double): Double =
        JavaFluidFittings.orificePressureLoss(d, dO, c, dp)

    /**
     * Permanent pressure loss of an orifice plate; Pa. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param c the argument c of the C function (see the page of this library)
     * @@param dp the argument dp of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificePressureLoss(d: Float, dO: Float, c: Float, dp: Float): Float =
        JavaFluidFittings.orificePressureLoss(d, dO, c, dp)

    /**
     * Loss coefficient of an orifice plate; dimensionless K. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param c the argument c of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeLossCoefficient(d: Double, dO: Double, c: Double): Double =
        JavaFluidFittings.orificeLossCoefficient(d, dO, c)

    /**
     * Loss coefficient of an orifice plate; dimensionless K. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param c the argument c of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeLossCoefficient(d: Float, dO: Float, c: Float): Float =
        JavaFluidFittings.orificeLossCoefficient(d, dO, c)

    /**
     * Discharge coefficient of an ISA 1932 nozzle; dimensionless C. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param reD the argument re_d of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun isa1932NozzleCoefficient(d: Double, dO: Double, reD: Double): Double =
        JavaFluidFittings.isa1932NozzleCoefficient(d, dO, reD)

    /**
     * Discharge coefficient of an ISA 1932 nozzle; dimensionless C. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param reD the argument re_d of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun isa1932NozzleCoefficient(d: Float, dO: Float, reD: Float): Float =
        JavaFluidFittings.isa1932NozzleCoefficient(d, dO, reD)

    /**
     * Discharge coefficient of a long radius nozzle; dimensionless C. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param reD the argument re_d of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun longRadiusNozzleCoefficient(d: Double, dO: Double, reD: Double): Double =
        JavaFluidFittings.longRadiusNozzleCoefficient(d, dO, reD)

    /**
     * Discharge coefficient of a long radius nozzle; dimensionless C. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param reD the argument re_d of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun longRadiusNozzleCoefficient(d: Float, dO: Float, reD: Float): Float =
        JavaFluidFittings.longRadiusNozzleCoefficient(d, dO, reD)

    /**
     * Discharge coefficient of a venturi nozzle; dimensionless C. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun venturiNozzleCoefficient(d: Double, dO: Double): Double =
        JavaFluidFittings.venturiNozzleCoefficient(d, dO)

    /**
     * Discharge coefficient of a venturi nozzle; dimensionless C. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun venturiNozzleCoefficient(d: Float, dO: Float): Float =
        JavaFluidFittings.venturiNozzleCoefficient(d, dO)

    /**
     * Expansibility of a nozzle; dimensionless epsilon. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param p1 the argument p1 of the C function (see the page of this library)
     * @@param p2 the argument p2 of the C function (see the page of this library)
     * @@param kappa the argument kappa of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun nozzleExpansibility(d: Double, dO: Double, p1: Double, p2: Double, kappa: Double): Double =
        JavaFluidFittings.nozzleExpansibility(d, dO, p1, p2, kappa)

    /**
     * Expansibility of a nozzle; dimensionless epsilon. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param p1 the argument p1 of the C function (see the page of this library)
     * @@param p2 the argument p2 of the C function (see the page of this library)
     * @@param kappa the argument kappa of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun nozzleExpansibility(d: Float, dO: Float, p1: Float, p2: Float, kappa: Float): Float =
        JavaFluidFittings.nozzleExpansibility(d, dO, p1, p2, kappa)

    /**
     * Discharge coefficient of an orifice plate; dimensionless C. taps is 0 (corner), 1 (flange) or 2 (D and D/2). In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param reD the argument re_d of the C function (see the page of this library)
     * @@param taps the argument taps of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeCoefficient(d: Double, dO: Double, reD: Double, taps: Taps = Taps.CORNER): Double =
        JavaFluidFittings.orificeCoefficient(d, dO, reD, taps)

    /**
     * Discharge coefficient of an orifice plate; dimensionless C. taps is 0 (corner), 1 (flange) or 2 (D and D/2). In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param reD the argument re_d of the C function (see the page of this library)
     * @@param taps the argument taps of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeCoefficient(d: Float, dO: Float, reD: Float, taps: Taps = Taps.CORNER): Float =
        JavaFluidFittings.orificeCoefficient(d, dO, reD, taps)

    /**
     * Mass flow of a meter from the pressure difference; kg/s. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). In double precision.
     *
     * @@param meter the argument meter of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param dp the argument dp of the C function (see the page of this library)
     * @@param rho the argument rho of the C function (see the page of this library)
     * @@param mu the argument mu of the C function (see the page of this library)
     * @@param epsilon the argument epsilon of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun massFlow(meter: Meter, d: Double, dO: Double, dp: Double, rho: Double, mu: Double, epsilon: Double = 1.0): Double =
        JavaFluidFittings.massFlow(meter, d, dO, dp, rho, mu, epsilon)

    /**
     * Mass flow of a meter from the pressure difference; kg/s. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). In single precision.
     *
     * @@param meter the argument meter of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param dp the argument dp of the C function (see the page of this library)
     * @@param rho the argument rho of the C function (see the page of this library)
     * @@param mu the argument mu of the C function (see the page of this library)
     * @@param epsilon the argument epsilon of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun massFlow(meter: Meter, d: Float, dO: Float, dp: Float, rho: Float, mu: Float, epsilon: Float = 1.0f): Float =
        JavaFluidFittings.massFlow(meter, d, dO, dp, rho, mu, epsilon)

    /**
     * Pressure difference of a meter from the mass flow; Pa. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). In double precision.
     *
     * @@param meter the argument meter of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param qm the argument qm of the C function (see the page of this library)
     * @@param rho the argument rho of the C function (see the page of this library)
     * @@param mu the argument mu of the C function (see the page of this library)
     * @@param epsilon the argument epsilon of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun differentialPressure(meter: Meter, d: Double, dO: Double, qm: Double, rho: Double, mu: Double, epsilon: Double = 1.0): Double =
        JavaFluidFittings.differentialPressure(meter, d, dO, qm, rho, mu, epsilon)

    /**
     * Pressure difference of a meter from the mass flow; Pa. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). In single precision.
     *
     * @@param meter the argument meter of the C function (see the page of this library)
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param qm the argument qm of the C function (see the page of this library)
     * @@param rho the argument rho of the C function (see the page of this library)
     * @@param mu the argument mu of the C function (see the page of this library)
     * @@param epsilon the argument epsilon of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun differentialPressure(meter: Meter, d: Float, dO: Float, qm: Float, rho: Float, mu: Float, epsilon: Float = 1.0f): Float =
        JavaFluidFittings.differentialPressure(meter, d, dO, qm, rho, mu, epsilon)

    /**
     * K of contraction beveled; dimensionless K. In double precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun contractionBeveled(d1: Double, d2: Double, l: Double, angle: Double): Double =
        JavaFluidFittings.contractionBeveled(d1, d2, l, angle)

    /**
     * K of contraction beveled; dimensionless K. In single precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun contractionBeveled(d1: Float, d2: Float, l: Float, angle: Float): Float =
        JavaFluidFittings.contractionBeveled(d1, d2, l, angle)

    /**
     * K of diffuser curved; dimensionless K. In double precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun diffuserCurved(d1: Double, d2: Double, l: Double): Double =
        JavaFluidFittings.diffuserCurved(d1, d2, l)

    /**
     * K of diffuser curved; dimensionless K. In single precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun diffuserCurved(d1: Float, d2: Float, l: Float): Float =
        JavaFluidFittings.diffuserCurved(d1, d2, l)

    /**
     * K of diffuser pipe reducer; dimensionless K. In double precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@param fd1 the argument fd1 of the C function (see the page of this library)
     * @@param fd2 the argument fd2 of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun diffuserPipeReducer(d1: Double, d2: Double, l: Double, fd1: Double, fd2: Double): Double =
        JavaFluidFittings.diffuserPipeReducer(d1, d2, l, fd1, fd2)

    /**
     * K of diffuser pipe reducer; dimensionless K. In single precision.
     *
     * @@param d1 the argument d1 of the C function (see the page of this library)
     * @@param d2 the argument d2 of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@param fd1 the argument fd1 of the C function (see the page of this library)
     * @@param fd2 the argument fd2 of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun diffuserPipeReducer(d1: Float, d2: Float, l: Float, fd1: Float, fd2: Float): Float =
        JavaFluidFittings.diffuserPipeReducer(d1, d2, l, fd1, fd2)

    /**
     * K of entrance beveled orifice; dimensionless K. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceBeveledOrifice(d: Double, dO: Double, l: Double, angle: Double): Double =
        JavaFluidFittings.entranceBeveledOrifice(d, dO, l, angle)

    /**
     * K of entrance beveled orifice; dimensionless K. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param l the argument l of the C function (see the page of this library)
     * @@param angle the argument angle of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun entranceBeveledOrifice(d: Float, dO: Float, l: Float, angle: Float): Float =
        JavaFluidFittings.entranceBeveledOrifice(d, dO, l, angle)

    /**
     * Discharge coefficient of a quarter-circle orifice; dimensionless C. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeQuarterCircleCoefficient(d: Double, dO: Double): Double =
        JavaFluidFittings.orificeQuarterCircleCoefficient(d, dO)

    /**
     * Discharge coefficient of a quarter-circle orifice; dimensionless C. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeQuarterCircleCoefficient(d: Float, dO: Float): Float =
        JavaFluidFittings.orificeQuarterCircleCoefficient(d, dO)

    /**
     * Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. In double precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param k the argument k of the C function (see the page of this library)
     * @@return the result as double
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeCoefficientFromLoss(d: Double, dO: Double, k: Double): Double =
        JavaFluidFittings.orificeCoefficientFromLoss(d, dO, k)

    /**
     * Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. In single precision.
     *
     * @@param d the argument d of the C function (see the page of this library)
     * @@param dO the argument d_o of the C function (see the page of this library)
     * @@param k the argument k of the C function (see the page of this library)
     * @@return the result as float
     * @@throws FluidFittingsException when the C library rejects the input or gives no value
     */
    fun orificeCoefficientFromLoss(d: Float, dO: Float, k: Float): Float =
        JavaFluidFittings.orificeCoefficientFromLoss(d, dO, k)

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param cv the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun cvToKv(cv: Measured): MeasuredResult =
        JavaFluidFittings.cvToKv(cv.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param kv the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kvToCv(kv: Measured): MeasuredResult =
        JavaFluidFittings.kvToCv(kv.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param k the measured input
     * @@param d the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kToKv(k: Measured, d: Measured): MeasuredResult =
        JavaFluidFittings.kToKv(k.toJava(), d.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param kv the measured input
     * @@param d the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kvToK(kv: Measured, d: Measured): MeasuredResult =
        JavaFluidFittings.kvToK(kv.toJava(), d.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param k the measured input
     * @@param d the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kToCv(k: Measured, d: Measured): MeasuredResult =
        JavaFluidFittings.kToCv(k.toJava(), d.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param cv the measured input
     * @@param d the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun cvToK(cv: Measured, d: Measured): MeasuredResult =
        JavaFluidFittings.cvToK(cv.toJava(), d.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param k1 the measured input
     * @@param d1 the measured input
     * @@param d2 the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun changeKBasis(k1: Measured, d1: Measured, d2: Measured): MeasuredResult =
        JavaFluidFittings.changeKBasis(k1.toJava(), d1.toJava(), d2.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param k the measured input
     * @@param rho the measured input
     * @@param v the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun pressureDrop(k: Measured, rho: Measured, v: Measured): MeasuredResult =
        JavaFluidFittings.pressureDrop(k.toJava(), rho.toJava(), v.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param dp the measured input
     * @@param rho the measured input
     * @@param v the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kFromPressureDrop(dp: Measured, rho: Measured, v: Measured): MeasuredResult =
        JavaFluidFittings.kFromPressureDrop(dp.toJava(), rho.toJava(), v.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d1 the measured input
     * @@param d2 the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun expansionSudden(d1: Measured, d2: Measured): MeasuredResult =
        JavaFluidFittings.expansionSudden(d1.toJava(), d2.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param rc the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceRounded(d: Measured, rc: Measured): MeasuredResult =
        JavaFluidFittings.entranceRounded(d.toJava(), rc.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param angle the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceAngled(angle: Measured): MeasuredResult =
        JavaFluidFittings.entranceAngled(angle.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param l the measured input
     * @@param angle the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceBeveled(d: Measured, l: Measured, angle: Measured): MeasuredResult =
        JavaFluidFittings.entranceBeveled(d.toJava(), l.toJava(), angle.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param t the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceDistance(d: Measured, t: Measured): MeasuredResult =
        JavaFluidFittings.entranceDistance(d.toJava(), t.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d1 the measured input
     * @@param d2 the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun contractionSudden(d1: Measured, d2: Measured): MeasuredResult =
        JavaFluidFittings.contractionSudden(d1.toJava(), d2.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d1 the measured input
     * @@param d2 the measured input
     * @@param rc the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun contractionRounded(d1: Measured, d2: Measured, rc: Measured): MeasuredResult =
        JavaFluidFittings.contractionRounded(d1.toJava(), d2.toJava(), rc.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d1 the measured input
     * @@param d2 the measured input
     * @@param angle the measured input
     * @@param fd the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun contractionConical(d1: Measured, d2: Measured, angle: Measured, fd: Measured): MeasuredResult =
        JavaFluidFittings.contractionConical(d1.toJava(), d2.toJava(), angle.toJava(), fd.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d1 the measured input
     * @@param d2 the measured input
     * @@param angle the measured input
     * @@param fd the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun diffuserConical(d1: Measured, d2: Measured, angle: Measured, fd: Measured): MeasuredResult =
        JavaFluidFittings.diffuserConical(d1.toJava(), d2.toJava(), angle.toJava(), fd.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param rc the measured input
     * @@param angle the measured input
     * @@param fd the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun bendRounded(d: Measured, rc: Measured, angle: Measured, fd: Measured): MeasuredResult =
        JavaFluidFittings.bendRounded(d.toJava(), rc.toJava(), angle.toJava(), fd.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param angle the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun bendMiter(angle: Measured): MeasuredResult =
        JavaFluidFittings.bendMiter(angle.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param p1 the measured input
     * @@param p2 the measured input
     * @@param kappa the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeExpansibility(d: Measured, dO: Measured, p1: Measured, p2: Measured, kappa: Measured): MeasuredResult =
        JavaFluidFittings.orificeExpansibility(d.toJava(), dO.toJava(), p1.toJava(), p2.toJava(), kappa.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param c the measured input
     * @@param dp the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificePressureLoss(d: Measured, dO: Measured, c: Measured, dp: Measured): MeasuredResult =
        JavaFluidFittings.orificePressureLoss(d.toJava(), dO.toJava(), c.toJava(), dp.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param c the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeLossCoefficient(d: Measured, dO: Measured, c: Measured): MeasuredResult =
        JavaFluidFittings.orificeLossCoefficient(d.toJava(), dO.toJava(), c.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param reD the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun isa1932NozzleCoefficient(d: Measured, dO: Measured, reD: Measured): MeasuredResult =
        JavaFluidFittings.isa1932NozzleCoefficient(d.toJava(), dO.toJava(), reD.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param reD the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun longRadiusNozzleCoefficient(d: Measured, dO: Measured, reD: Measured): MeasuredResult =
        JavaFluidFittings.longRadiusNozzleCoefficient(d.toJava(), dO.toJava(), reD.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun venturiNozzleCoefficient(d: Measured, dO: Measured): MeasuredResult =
        JavaFluidFittings.venturiNozzleCoefficient(d.toJava(), dO.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param p1 the measured input
     * @@param p2 the measured input
     * @@param kappa the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun nozzleExpansibility(d: Measured, dO: Measured, p1: Measured, p2: Measured, kappa: Measured): MeasuredResult =
        JavaFluidFittings.nozzleExpansibility(d.toJava(), dO.toJava(), p1.toJava(), p2.toJava(), kappa.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param reD the measured input
     * @@param taps the fixed taps
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeCoefficient(d: Measured, dO: Measured, reD: Measured, taps: Taps = Taps.CORNER): MeasuredResult =
        JavaFluidFittings.orificeCoefficient(d.toJava(), dO.toJava(), reD.toJava(), taps).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param dp the measured input
     * @@param rho the measured input
     * @@param mu the measured input
     * @@param epsilon the measured input
     * @@param meter the fixed meter
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun massFlow(meter: Meter, d: Measured, dO: Measured, dp: Measured, rho: Measured, mu: Measured, epsilon: Measured = Measured.exact(1.0)): MeasuredResult =
        JavaFluidFittings.massFlow(meter, d.toJava(), dO.toJava(), dp.toJava(), rho.toJava(), mu.toJava(), epsilon.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param qm the measured input
     * @@param rho the measured input
     * @@param mu the measured input
     * @@param epsilon the measured input
     * @@param meter the fixed meter
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun differentialPressure(meter: Meter, d: Measured, dO: Measured, qm: Measured, rho: Measured, mu: Measured, epsilon: Measured = Measured.exact(1.0)): MeasuredResult =
        JavaFluidFittings.differentialPressure(meter, d.toJava(), dO.toJava(), qm.toJava(), rho.toJava(), mu.toJava(), epsilon.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d1 the measured input
     * @@param d2 the measured input
     * @@param l the measured input
     * @@param angle the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun contractionBeveled(d1: Measured, d2: Measured, l: Measured, angle: Measured): MeasuredResult =
        JavaFluidFittings.contractionBeveled(d1.toJava(), d2.toJava(), l.toJava(), angle.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d1 the measured input
     * @@param d2 the measured input
     * @@param l the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun diffuserCurved(d1: Measured, d2: Measured, l: Measured): MeasuredResult =
        JavaFluidFittings.diffuserCurved(d1.toJava(), d2.toJava(), l.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d1 the measured input
     * @@param d2 the measured input
     * @@param l the measured input
     * @@param fd1 the measured input
     * @@param fd2 the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun diffuserPipeReducer(d1: Measured, d2: Measured, l: Measured, fd1: Measured, fd2: Measured): MeasuredResult =
        JavaFluidFittings.diffuserPipeReducer(d1.toJava(), d2.toJava(), l.toJava(), fd1.toJava(), fd2.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param l the measured input
     * @@param angle the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceBeveledOrifice(d: Measured, dO: Measured, l: Measured, angle: Measured): MeasuredResult =
        JavaFluidFittings.entranceBeveledOrifice(d.toJava(), dO.toJava(), l.toJava(), angle.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeQuarterCircleCoefficient(d: Measured, dO: Measured): MeasuredResult =
        JavaFluidFittings.orificeQuarterCircleCoefficient(d.toJava(), dO.toJava()).toKotlin()

    /**
     * Same as the plain method, with every real input measured; propagates the uncertainty.
     *
     * @@param d the measured input
     * @@param dO the measured input
     * @@param k the measured input
     * @@return the value, standard deviation, gradient and warnings
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeCoefficientFromLoss(d: Measured, dO: Measured, k: Measured): MeasuredResult =
        JavaFluidFittings.orificeCoefficientFromLoss(d.toJava(), dO.toJava(), k.toJava()).toKotlin()
}
