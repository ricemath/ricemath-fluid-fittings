// Generated from capi/include/ricemath_fluidfittings.h.
using System.Runtime.InteropServices;

namespace RiceMath.FluidFittings;

internal static partial class Native
{
    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_cv_to_kv")]
    internal static partial int CvToKv(double cv, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_cv_to_kv_f32")]
    internal static partial int CvToKvF32(float cv, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_kv_to_cv")]
    internal static partial int KvToCv(double kv, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_kv_to_cv_f32")]
    internal static partial int KvToCvF32(float kv, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_k_to_kv")]
    internal static partial int KToKv(double k, double d, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_k_to_kv_f32")]
    internal static partial int KToKvF32(float k, float d, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_kv_to_k")]
    internal static partial int KvToK(double kv, double d, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_kv_to_k_f32")]
    internal static partial int KvToKF32(float kv, float d, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_k_to_cv")]
    internal static partial int KToCv(double k, double d, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_k_to_cv_f32")]
    internal static partial int KToCvF32(float k, float d, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_cv_to_k")]
    internal static partial int CvToK(double cv, double d, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_cv_to_k_f32")]
    internal static partial int CvToKF32(float cv, float d, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_change_k_basis")]
    internal static partial int ChangeKBasis(double k1, double d1, double d2, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_change_k_basis_f32")]
    internal static partial int ChangeKBasisF32(float k1, float d1, float d2, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_pressure_drop")]
    internal static partial int PressureDrop(double k, double rho, double v, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_pressure_drop_f32")]
    internal static partial int PressureDropF32(float k, float rho, float v, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_k_from_pressure_drop")]
    internal static partial int KFromPressureDrop(double dp, double rho, double v, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_k_from_pressure_drop_f32")]
    internal static partial int KFromPressureDropF32(float dp, float rho, float v, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_expansion_sudden")]
    internal static partial int ExpansionSudden(double d1, double d2, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_expansion_sudden_f32")]
    internal static partial int ExpansionSuddenF32(float d1, float d2, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_sharp")]
    internal static partial int EntranceSharp(out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_sharp_f32")]
    internal static partial int EntranceSharpF32(out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_exit_normal")]
    internal static partial int ExitNormal(out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_exit_normal_f32")]
    internal static partial int ExitNormalF32(out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_rounded")]
    internal static partial int EntranceRounded(double d, double rc, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_rounded_f32")]
    internal static partial int EntranceRoundedF32(float d, float rc, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_angled")]
    internal static partial int EntranceAngled(double angle, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_angled_f32")]
    internal static partial int EntranceAngledF32(float angle, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_beveled")]
    internal static partial int EntranceBeveled(double d, double l, double angle, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_beveled_f32")]
    internal static partial int EntranceBeveledF32(float d, float l, float angle, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_distance")]
    internal static partial int EntranceDistance(double d, double t, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_distance_f32")]
    internal static partial int EntranceDistanceF32(float d, float t, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_sudden")]
    internal static partial int ContractionSudden(double d1, double d2, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_sudden_f32")]
    internal static partial int ContractionSuddenF32(float d1, float d2, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_rounded")]
    internal static partial int ContractionRounded(double d1, double d2, double rc, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_rounded_f32")]
    internal static partial int ContractionRoundedF32(float d1, float d2, float rc, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_conical")]
    internal static partial int ContractionConical(double d1, double d2, double angle, double fd, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_conical_f32")]
    internal static partial int ContractionConicalF32(float d1, float d2, float angle, float fd, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_diffuser_conical")]
    internal static partial int DiffuserConical(double d1, double d2, double angle, double fd, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_diffuser_conical_f32")]
    internal static partial int DiffuserConicalF32(float d1, float d2, float angle, float fd, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_bend_rounded")]
    internal static partial int BendRounded(double d, double rc, double angle, double fd, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_bend_rounded_f32")]
    internal static partial int BendRoundedF32(float d, float rc, float angle, float fd, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_bend_miter")]
    internal static partial int BendMiter(double angle, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_bend_miter_f32")]
    internal static partial int BendMiterF32(float angle, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_expansibility")]
    internal static partial int OrificeExpansibility(double d, double dO, double p1, double p2, double kappa, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_expansibility_f32")]
    internal static partial int OrificeExpansibilityF32(float d, float dO, float p1, float p2, float kappa, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_pressure_loss")]
    internal static partial int OrificePressureLoss(double d, double dO, double c, double dp, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_pressure_loss_f32")]
    internal static partial int OrificePressureLossF32(float d, float dO, float c, float dp, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_loss_coefficient")]
    internal static partial int OrificeLossCoefficient(double d, double dO, double c, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_loss_coefficient_f32")]
    internal static partial int OrificeLossCoefficientF32(float d, float dO, float c, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_isa_1932_nozzle_coefficient")]
    internal static partial int Isa1932NozzleCoefficient(double d, double dO, double reD, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_isa_1932_nozzle_coefficient_f32")]
    internal static partial int Isa1932NozzleCoefficientF32(float d, float dO, float reD, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_long_radius_nozzle_coefficient")]
    internal static partial int LongRadiusNozzleCoefficient(double d, double dO, double reD, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_long_radius_nozzle_coefficient_f32")]
    internal static partial int LongRadiusNozzleCoefficientF32(float d, float dO, float reD, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_venturi_nozzle_coefficient")]
    internal static partial int VenturiNozzleCoefficient(double d, double dO, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_venturi_nozzle_coefficient_f32")]
    internal static partial int VenturiNozzleCoefficientF32(float d, float dO, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_nozzle_expansibility")]
    internal static partial int NozzleExpansibility(double d, double dO, double p1, double p2, double kappa, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_nozzle_expansibility_f32")]
    internal static partial int NozzleExpansibilityF32(float d, float dO, float p1, float p2, float kappa, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_coefficient")]
    internal static partial int OrificeCoefficient(double d, double dO, double reD, int taps, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_coefficient_f32")]
    internal static partial int OrificeCoefficientF32(float d, float dO, float reD, int taps, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_mass_flow")]
    internal static partial int MassFlow(int meter, double d, double dO, double dp, double rho, double mu, double epsilon, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_mass_flow_f32")]
    internal static partial int MassFlowF32(int meter, float d, float dO, float dp, float rho, float mu, float epsilon, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_differential_pressure")]
    internal static partial int DifferentialPressure(int meter, double d, double dO, double qm, double rho, double mu, double epsilon, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_differential_pressure_f32")]
    internal static partial int DifferentialPressureF32(int meter, float d, float dO, float qm, float rho, float mu, float epsilon, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_beveled")]
    internal static partial int ContractionBeveled(double d1, double d2, double l, double angle, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_contraction_beveled_f32")]
    internal static partial int ContractionBeveledF32(float d1, float d2, float l, float angle, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_diffuser_curved")]
    internal static partial int DiffuserCurved(double d1, double d2, double l, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_diffuser_curved_f32")]
    internal static partial int DiffuserCurvedF32(float d1, float d2, float l, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_diffuser_pipe_reducer")]
    internal static partial int DiffuserPipeReducer(double d1, double d2, double l, double fd1, double fd2, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_diffuser_pipe_reducer_f32")]
    internal static partial int DiffuserPipeReducerF32(float d1, float d2, float l, float fd1, float fd2, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_beveled_orifice")]
    internal static partial int EntranceBeveledOrifice(double d, double dO, double l, double angle, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_entrance_beveled_orifice_f32")]
    internal static partial int EntranceBeveledOrificeF32(float d, float dO, float l, float angle, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_quarter_circle_coefficient")]
    internal static partial int OrificeQuarterCircleCoefficient(double d, double dO, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_quarter_circle_coefficient_f32")]
    internal static partial int OrificeQuarterCircleCoefficientF32(float d, float dO, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_coefficient_from_loss")]
    internal static partial int OrificeCoefficientFromLoss(double d, double dO, double k, out double output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_orifice_coefficient_from_loss_f32")]
    internal static partial int OrificeCoefficientFromLossF32(float d, float dO, float k, out float output, ref ErrorDetail detail);

    [LibraryImport("ricemath_fluid_fittings_capi", EntryPoint = "rm_fluidfittings_version")]
    internal static partial IntPtr Version();
}
