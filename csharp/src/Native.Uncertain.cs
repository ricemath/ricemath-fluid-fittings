// Generated from capi/include/ricemath_fluid_fittings_uncertain.h.
using System.Runtime.InteropServices;

namespace RiceMath.FluidFittings;

internal static partial class Native
{
    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_cv_to_kv_propagate")]
    internal static partial int CvToKvPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_kv_to_cv_propagate")]
    internal static partial int KvToCvPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_k_to_kv_propagate")]
    internal static partial int KToKvPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_kv_to_k_propagate")]
    internal static partial int KvToKPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_k_to_cv_propagate")]
    internal static partial int KToCvPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_cv_to_k_propagate")]
    internal static partial int CvToKPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_change_k_basis_propagate")]
    internal static partial int ChangeKBasisPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_pressure_drop_propagate")]
    internal static partial int PressureDropPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_k_from_pressure_drop_propagate")]
    internal static partial int KFromPressureDropPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_expansion_sudden_propagate")]
    internal static partial int ExpansionSuddenPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_rounded_propagate")]
    internal static partial int EntranceRoundedPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_angled_propagate")]
    internal static partial int EntranceAngledPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_beveled_propagate")]
    internal static partial int EntranceBeveledPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_distance_propagate")]
    internal static partial int EntranceDistancePropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_sudden_propagate")]
    internal static partial int ContractionSuddenPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_rounded_propagate")]
    internal static partial int ContractionRoundedPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_conical_propagate")]
    internal static partial int ContractionConicalPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_diffuser_conical_propagate")]
    internal static partial int DiffuserConicalPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_bend_rounded_propagate")]
    internal static partial int BendRoundedPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_bend_miter_propagate")]
    internal static partial int BendMiterPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_expansibility_propagate")]
    internal static partial int OrificeExpansibilityPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_pressure_loss_propagate")]
    internal static partial int OrificePressureLossPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_loss_coefficient_propagate")]
    internal static partial int OrificeLossCoefficientPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_isa_1932_nozzle_coefficient_propagate")]
    internal static partial int Isa1932NozzleCoefficientPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_long_radius_nozzle_coefficient_propagate")]
    internal static partial int LongRadiusNozzleCoefficientPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_venturi_nozzle_coefficient_propagate")]
    internal static partial int VenturiNozzleCoefficientPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_nozzle_expansibility_propagate")]
    internal static partial int NozzleExpansibilityPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_coefficient_propagate")]
    internal static partial int OrificeCoefficientPropagate(double[] value, double[] stdDev, int taps, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_mass_flow_propagate")]
    internal static partial int MassFlowPropagate(int meter, double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_differential_pressure_propagate")]
    internal static partial int DifferentialPressurePropagate(int meter, double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_beveled_propagate")]
    internal static partial int ContractionBeveledPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_diffuser_curved_propagate")]
    internal static partial int DiffuserCurvedPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_diffuser_pipe_reducer_propagate")]
    internal static partial int DiffuserPipeReducerPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_beveled_orifice_propagate")]
    internal static partial int EntranceBeveledOrificePropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_quarter_circle_coefficient_propagate")]
    internal static partial int OrificeQuarterCircleCoefficientPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_coefficient_from_loss_propagate")]
    internal static partial int OrificeCoefficientFromLossPropagate(double[] value, double[] stdDev, double[]? corr, out double outValue, out double outStdDev, out int note, [Out] double[] grad, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluid_fittings_note_text")]
    internal static partial IntPtr NoteText(int note);
}
