// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.fluidfittings.kotlin

import com.ricemath.fluidfittings.Uncertain as JavaUncertain

/** Lower-level propagation calls over arrays of inputs. */
object Uncertain {
    /**
     * Propagates uncertainty through `change_k_basis`.
     *
     * @@param value k1, d1, d2
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun changeKBasisPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.changeKBasisPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `pressure_drop`.
     *
     * @@param value k, rho, v
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun pressureDropPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.pressureDropPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `k_from_pressure_drop`.
     *
     * @@param value dp, rho, v
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kFromPressureDropPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.kFromPressureDropPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `entrance_angled`.
     *
     * @@param value angle
     * @@param stdDev the standard deviation
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceAngledPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.entranceAngledPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `cv_to_kv`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun cvToKvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.cvToKvPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `kv_to_cv`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kvToCvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.kvToCvPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `k_to_kv`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kToKvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.kToKvPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `kv_to_k`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kvToKPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.kvToKPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `k_to_cv`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun kToCvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.kToCvPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `cv_to_k`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun cvToKPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.cvToKPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `expansion_sudden`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun expansionSuddenPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.expansionSuddenPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `entrance_rounded`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceRoundedPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.entranceRoundedPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `entrance_beveled`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceBeveledPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.entranceBeveledPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `entrance_distance`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceDistancePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.entranceDistancePropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `contraction_sudden`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun contractionSuddenPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.contractionSuddenPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `contraction_rounded`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun contractionRoundedPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.contractionRoundedPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `contraction_conical`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun contractionConicalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.contractionConicalPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `diffuser_conical`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun diffuserConicalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.diffuserConicalPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `bend_rounded`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun bendRoundedPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.bendRoundedPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `bend_miter`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun bendMiterPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.bendMiterPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `orifice_expansibility`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeExpansibilityPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.orificeExpansibilityPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `orifice_pressure_loss`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificePressureLossPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.orificePressureLossPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `orifice_loss_coefficient`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeLossCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.orificeLossCoefficientPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `isa_1932_nozzle_coefficient`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun isa1932NozzleCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.isa1932NozzleCoefficientPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `long_radius_nozzle_coefficient`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun longRadiusNozzleCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.longRadiusNozzleCoefficientPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `venturi_nozzle_coefficient`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun venturiNozzleCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.venturiNozzleCoefficientPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `nozzle_expansibility`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun nozzleExpansibilityPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.nozzleExpansibilityPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `orifice_coefficient`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param taps the fixed taps
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, taps: Taps = Taps.CORNER, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.orificeCoefficientPropagate(value, stdDev, taps, corr).toKotlin()

    /**
     * Propagates uncertainty through `mass_flow`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param meter the fixed meter
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun massFlowPropagate(meter: Meter, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.massFlowPropagate(meter, value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `differential_pressure`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param meter the fixed meter
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun differentialPressurePropagate(meter: Meter, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.differentialPressurePropagate(meter, value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `contraction_beveled`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun contractionBeveledPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.contractionBeveledPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `diffuser_curved`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun diffuserCurvedPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.diffuserCurvedPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `diffuser_pipe_reducer`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun diffuserPipeReducerPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.diffuserPipeReducerPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `entrance_beveled_orifice`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun entranceBeveledOrificePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.entranceBeveledOrificePropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `orifice_quarter_circle_coefficient`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeQuarterCircleCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.orificeQuarterCircleCoefficientPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through `orifice_coefficient_from_loss`.
     *
     * @@param value the real inputs in the order of the plain method
     * @@param stdDev the standard deviations in the same order
     * @@param corr the row-major correlation matrix, or null for the identity
     * @@return the result
     * @@throws FluidFittingsException when the C library rejects the input
     */
    fun orificeCoefficientFromLossPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): MeasuredResult =
        JavaUncertain.orificeCoefficientFromLossPropagate(value, stdDev, corr).toKotlin()
}
