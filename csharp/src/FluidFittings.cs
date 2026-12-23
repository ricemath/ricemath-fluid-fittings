namespace RiceMath.FluidFittings;

/// <summary>The functions of the library. Each method keeps no state.</summary>
public static partial class FluidFittings
{
    /// <summary>valve: Kv from Cv; m^3/h.</summary>
    public static double CvToKv(double cv)
    {
        ErrorDetail detail = default;
        int status = Native.CvToKv(cv, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: Kv from Cv; m^3/h. Single precision.</summary>
    public static float CvToKv(float cv)
    {
        ErrorDetail detail = default;
        int status = Native.CvToKvF32(cv, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: Cv from Kv; US gal/min.</summary>
    public static double KvToCv(double kv)
    {
        ErrorDetail detail = default;
        int status = Native.KvToCv(kv, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: Cv from Kv; US gal/min. Single precision.</summary>
    public static float KvToCv(float kv)
    {
        ErrorDetail detail = default;
        int status = Native.KvToCvF32(kv, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: Kv from K and the pipe diameter; m^3/h.</summary>
    public static double KToKv(double k, double d)
    {
        ErrorDetail detail = default;
        int status = Native.KToKv(k, d, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: Kv from K and the pipe diameter; m^3/h. Single precision.</summary>
    public static float KToKv(float k, float d)
    {
        ErrorDetail detail = default;
        int status = Native.KToKvF32(k, d, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: K from Kv and the pipe diameter; dimensionless K.</summary>
    public static double KvToK(double kv, double d)
    {
        ErrorDetail detail = default;
        int status = Native.KvToK(kv, d, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: K from Kv and the pipe diameter; dimensionless K. Single precision.</summary>
    public static float KvToK(float kv, float d)
    {
        ErrorDetail detail = default;
        int status = Native.KvToKF32(kv, d, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: Cv from K and the pipe diameter; US gal/min.</summary>
    public static double KToCv(double k, double d)
    {
        ErrorDetail detail = default;
        int status = Native.KToCv(k, d, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: Cv from K and the pipe diameter; US gal/min. Single precision.</summary>
    public static float KToCv(float k, float d)
    {
        ErrorDetail detail = default;
        int status = Native.KToCvF32(k, d, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: K from Cv and the pipe diameter; dimensionless K.</summary>
    public static double CvToK(double cv, double d)
    {
        ErrorDetail detail = default;
        int status = Native.CvToK(cv, d, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>valve: K from Cv and the pipe diameter; dimensionless K. Single precision.</summary>
    public static float CvToK(float cv, float d)
    {
        ErrorDetail detail = default;
        int status = Native.CvToKF32(cv, d, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>basis: K on a new diameter basis; dimensionless K.</summary>
    public static double ChangeKBasis(double k1, double d1, double d2)
    {
        ErrorDetail detail = default;
        int status = Native.ChangeKBasis(k1, d1, d2, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>basis: K on a new diameter basis; dimensionless K. Single precision.</summary>
    public static float ChangeKBasis(float k1, float d1, float d2)
    {
        ErrorDetail detail = default;
        int status = Native.ChangeKBasisF32(k1, d1, d2, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>basis: Pressure drop from K, density and velocity; Pa.</summary>
    public static double PressureDrop(double k, double rho, double v)
    {
        ErrorDetail detail = default;
        int status = Native.PressureDrop(k, rho, v, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>basis: Pressure drop from K, density and velocity; Pa. Single precision.</summary>
    public static float PressureDrop(float k, float rho, float v)
    {
        ErrorDetail detail = default;
        int status = Native.PressureDropF32(k, rho, v, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>basis: K from pressure drop, density and velocity; dimensionless K.</summary>
    public static double KFromPressureDrop(double dp, double rho, double v)
    {
        ErrorDetail detail = default;
        int status = Native.KFromPressureDrop(dp, rho, v, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>basis: K from pressure drop, density and velocity; dimensionless K. Single precision.</summary>
    public static float KFromPressureDrop(float dp, float rho, float v)
    {
        ErrorDetail detail = default;
        int status = Native.KFromPressureDropF32(dp, rho, v, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K.</summary>
    public static double ExpansionSudden(double d1, double d2)
    {
        ErrorDetail detail = default;
        int status = Native.ExpansionSudden(d1, d2, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K. Single precision.</summary>
    public static float ExpansionSudden(float d1, float d2)
    {
        ErrorDetail detail = default;
        int status = Native.ExpansionSuddenF32(d1, d2, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of a sharp entrance; dimensionless K.</summary>
    public static double EntranceSharp()
    {
        ErrorDetail detail = default;
        int status = Native.EntranceSharp(out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of a sharp entrance; dimensionless K. Single precision.</summary>
    public static float EntranceSharpF32()
    {
        ErrorDetail detail = default;
        int status = Native.EntranceSharpF32(out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of a normal exit; dimensionless K.</summary>
    public static double ExitNormal()
    {
        ErrorDetail detail = default;
        int status = Native.ExitNormal(out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of a normal exit; dimensionless K. Single precision.</summary>
    public static float ExitNormalF32()
    {
        ErrorDetail detail = default;
        int status = Native.ExitNormalF32(out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of a rounded entrance; dimensionless K.</summary>
    public static double EntranceRounded(double d, double rc)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceRounded(d, rc, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of a rounded entrance; dimensionless K. Single precision.</summary>
    public static float EntranceRounded(float d, float rc)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceRoundedF32(d, rc, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of an angled entrance; dimensionless K. The angle is in degrees.</summary>
    public static double EntranceAngled(double angle)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceAngled(angle, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of an angled entrance; dimensionless K. The angle is in degrees. Single precision.</summary>
    public static float EntranceAngled(float angle)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceAngledF32(angle, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of a beveled entrance; dimensionless K. The angle is in degrees.</summary>
    public static double EntranceBeveled(double d, double l, double angle)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceBeveled(d, l, angle, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of a beveled entrance; dimensionless K. The angle is in degrees. Single precision.</summary>
    public static float EntranceBeveled(float d, float l, float angle)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceBeveledF32(d, l, angle, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of an entrance with a protruding pipe; dimensionless K.</summary>
    public static double EntranceDistance(double d, double t)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceDistance(d, t, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of an entrance with a protruding pipe; dimensionless K. Single precision.</summary>
    public static float EntranceDistance(float d, float t)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceDistanceF32(d, t, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>contraction: K of a sudden contraction; dimensionless K.</summary>
    public static double ContractionSudden(double d1, double d2)
    {
        ErrorDetail detail = default;
        int status = Native.ContractionSudden(d1, d2, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>contraction: K of a sudden contraction; dimensionless K. Single precision.</summary>
    public static float ContractionSudden(float d1, float d2)
    {
        ErrorDetail detail = default;
        int status = Native.ContractionSuddenF32(d1, d2, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>contraction: K of a rounded contraction; dimensionless K.</summary>
    public static double ContractionRounded(double d1, double d2, double rc)
    {
        ErrorDetail detail = default;
        int status = Native.ContractionRounded(d1, d2, rc, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>contraction: K of a rounded contraction; dimensionless K. Single precision.</summary>
    public static float ContractionRounded(float d1, float d2, float rc)
    {
        ErrorDetail detail = default;
        int status = Native.ContractionRoundedF32(d1, d2, rc, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>contraction: K of a conical contraction; dimensionless K. The angle is in degrees.</summary>
    public static double ContractionConical(double d1, double d2, double angle, double fd)
    {
        ErrorDetail detail = default;
        int status = Native.ContractionConical(d1, d2, angle, fd, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>contraction: K of a conical contraction; dimensionless K. The angle is in degrees. Single precision.</summary>
    public static float ContractionConical(float d1, float d2, float angle, float fd)
    {
        ErrorDetail detail = default;
        int status = Native.ContractionConicalF32(d1, d2, angle, fd, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees.</summary>
    public static double DiffuserConical(double d1, double d2, double angle, double fd)
    {
        ErrorDetail detail = default;
        int status = Native.DiffuserConical(d1, d2, angle, fd, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees. Single precision.</summary>
    public static float DiffuserConical(float d1, float d2, float angle, float fd)
    {
        ErrorDetail detail = default;
        int status = Native.DiffuserConicalF32(d1, d2, angle, fd, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>bend: K of a rounded bend; dimensionless K. The angle is in degrees.</summary>
    public static double BendRounded(double d, double rc, double angle, double fd)
    {
        ErrorDetail detail = default;
        int status = Native.BendRounded(d, rc, angle, fd, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>bend: K of a rounded bend; dimensionless K. The angle is in degrees. Single precision.</summary>
    public static float BendRounded(float d, float rc, float angle, float fd)
    {
        ErrorDetail detail = default;
        int status = Native.BendRoundedF32(d, rc, angle, fd, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>bend: K of a miter bend; dimensionless K. The angle is in degrees.</summary>
    public static double BendMiter(double angle)
    {
        ErrorDetail detail = default;
        int status = Native.BendMiter(angle, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>bend: K of a miter bend; dimensionless K. The angle is in degrees. Single precision.</summary>
    public static float BendMiter(float angle)
    {
        ErrorDetail detail = default;
        int status = Native.BendMiterF32(angle, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Expansibility of an orifice plate; dimensionless epsilon.</summary>
    public static double OrificeExpansibility(double d, double dO, double p1, double p2, double kappa)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeExpansibility(d, dO, p1, p2, kappa, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Expansibility of an orifice plate; dimensionless epsilon. Single precision.</summary>
    public static float OrificeExpansibility(float d, float dO, float p1, float p2, float kappa)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeExpansibilityF32(d, dO, p1, p2, kappa, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Permanent pressure loss of an orifice plate; Pa.</summary>
    public static double OrificePressureLoss(double d, double dO, double c, double dp)
    {
        ErrorDetail detail = default;
        int status = Native.OrificePressureLoss(d, dO, c, dp, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Permanent pressure loss of an orifice plate; Pa. Single precision.</summary>
    public static float OrificePressureLoss(float d, float dO, float c, float dp)
    {
        ErrorDetail detail = default;
        int status = Native.OrificePressureLossF32(d, dO, c, dp, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Loss coefficient of an orifice plate; dimensionless K.</summary>
    public static double OrificeLossCoefficient(double d, double dO, double c)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeLossCoefficient(d, dO, c, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Loss coefficient of an orifice plate; dimensionless K. Single precision.</summary>
    public static float OrificeLossCoefficient(float d, float dO, float c)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeLossCoefficientF32(d, dO, c, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C.</summary>
    public static double Isa1932NozzleCoefficient(double d, double dO, double reD)
    {
        ErrorDetail detail = default;
        int status = Native.Isa1932NozzleCoefficient(d, dO, reD, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C. Single precision.</summary>
    public static float Isa1932NozzleCoefficient(float d, float dO, float reD)
    {
        ErrorDetail detail = default;
        int status = Native.Isa1932NozzleCoefficientF32(d, dO, reD, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>nozzle: Discharge coefficient of a long radius nozzle; dimensionless C.</summary>
    public static double LongRadiusNozzleCoefficient(double d, double dO, double reD)
    {
        ErrorDetail detail = default;
        int status = Native.LongRadiusNozzleCoefficient(d, dO, reD, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>nozzle: Discharge coefficient of a long radius nozzle; dimensionless C. Single precision.</summary>
    public static float LongRadiusNozzleCoefficient(float d, float dO, float reD)
    {
        ErrorDetail detail = default;
        int status = Native.LongRadiusNozzleCoefficientF32(d, dO, reD, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>nozzle: Discharge coefficient of a venturi nozzle; dimensionless C.</summary>
    public static double VenturiNozzleCoefficient(double d, double dO)
    {
        ErrorDetail detail = default;
        int status = Native.VenturiNozzleCoefficient(d, dO, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>nozzle: Discharge coefficient of a venturi nozzle; dimensionless C. Single precision.</summary>
    public static float VenturiNozzleCoefficient(float d, float dO)
    {
        ErrorDetail detail = default;
        int status = Native.VenturiNozzleCoefficientF32(d, dO, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>nozzle: Expansibility of a nozzle; dimensionless epsilon.</summary>
    public static double NozzleExpansibility(double d, double dO, double p1, double p2, double kappa)
    {
        ErrorDetail detail = default;
        int status = Native.NozzleExpansibility(d, dO, p1, p2, kappa, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>nozzle: Expansibility of a nozzle; dimensionless epsilon. Single precision.</summary>
    public static float NozzleExpansibility(float d, float dO, float p1, float p2, float kappa)
    {
        ErrorDetail detail = default;
        int status = Native.NozzleExpansibilityF32(d, dO, p1, p2, kappa, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Discharge coefficient of an orifice plate; dimensionless C. taps is 0 (corner), 1 (flange) or 2 (D and D/2).</summary>
    public static double OrificeCoefficient(double d, double dO, double reD, Taps taps)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeCoefficient(d, dO, reD, (int)taps, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Discharge coefficient of an orifice plate; dimensionless C. taps is 0 (corner), 1 (flange) or 2 (D and D/2). Single precision.</summary>
    public static float OrificeCoefficient(float d, float dO, float reD, Taps taps)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeCoefficientF32(d, dO, reD, (int)taps, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>flow: Mass flow of a meter from the pressure difference; kg/s. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*).</summary>
    public static double MassFlow(Meter meter, double d, double dO, double dp, double rho, double mu, double epsilon)
    {
        ErrorDetail detail = default;
        int status = Native.MassFlow((int)meter, d, dO, dp, rho, mu, epsilon, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>flow: Mass flow of a meter from the pressure difference; kg/s. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). Single precision.</summary>
    public static float MassFlow(Meter meter, float d, float dO, float dp, float rho, float mu, float epsilon)
    {
        ErrorDetail detail = default;
        int status = Native.MassFlowF32((int)meter, d, dO, dp, rho, mu, epsilon, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>flow: Pressure difference of a meter from the mass flow; Pa. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*).</summary>
    public static double DifferentialPressure(Meter meter, double d, double dO, double qm, double rho, double mu, double epsilon)
    {
        ErrorDetail detail = default;
        int status = Native.DifferentialPressure((int)meter, d, dO, qm, rho, mu, epsilon, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>flow: Pressure difference of a meter from the mass flow; Pa. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). Single precision.</summary>
    public static float DifferentialPressure(Meter meter, float d, float dO, float qm, float rho, float mu, float epsilon)
    {
        ErrorDetail detail = default;
        int status = Native.DifferentialPressureF32((int)meter, d, dO, qm, rho, mu, epsilon, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>contraction: K of contraction beveled; dimensionless K.</summary>
    public static double ContractionBeveled(double d1, double d2, double l, double angle)
    {
        ErrorDetail detail = default;
        int status = Native.ContractionBeveled(d1, d2, l, angle, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>contraction: K of contraction beveled; dimensionless K. Single precision.</summary>
    public static float ContractionBeveled(float d1, float d2, float l, float angle)
    {
        ErrorDetail detail = default;
        int status = Native.ContractionBeveledF32(d1, d2, l, angle, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>diffuser: K of diffuser curved; dimensionless K.</summary>
    public static double DiffuserCurved(double d1, double d2, double l)
    {
        ErrorDetail detail = default;
        int status = Native.DiffuserCurved(d1, d2, l, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>diffuser: K of diffuser curved; dimensionless K. Single precision.</summary>
    public static float DiffuserCurved(float d1, float d2, float l)
    {
        ErrorDetail detail = default;
        int status = Native.DiffuserCurvedF32(d1, d2, l, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>diffuser: K of diffuser pipe reducer; dimensionless K.</summary>
    public static double DiffuserPipeReducer(double d1, double d2, double l, double fd1, double fd2)
    {
        ErrorDetail detail = default;
        int status = Native.DiffuserPipeReducer(d1, d2, l, fd1, fd2, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>diffuser: K of diffuser pipe reducer; dimensionless K. Single precision.</summary>
    public static float DiffuserPipeReducer(float d1, float d2, float l, float fd1, float fd2)
    {
        ErrorDetail detail = default;
        int status = Native.DiffuserPipeReducerF32(d1, d2, l, fd1, fd2, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of entrance beveled orifice; dimensionless K.</summary>
    public static double EntranceBeveledOrifice(double d, double dO, double l, double angle)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceBeveledOrifice(d, dO, l, angle, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>entrance: K of entrance beveled orifice; dimensionless K. Single precision.</summary>
    public static float EntranceBeveledOrifice(float d, float dO, float l, float angle)
    {
        ErrorDetail detail = default;
        int status = Native.EntranceBeveledOrificeF32(d, dO, l, angle, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C.</summary>
    public static double OrificeQuarterCircleCoefficient(double d, double dO)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeQuarterCircleCoefficient(d, dO, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C. Single precision.</summary>
    public static float OrificeQuarterCircleCoefficient(float d, float dO)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeQuarterCircleCoefficientF32(d, dO, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C.</summary>
    public static double OrificeCoefficientFromLoss(double d, double dO, double k)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeCoefficientFromLoss(d, dO, k, out double output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

    /// <summary>orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. Single precision.</summary>
    public static float OrificeCoefficientFromLoss(float d, float dO, float k)
    {
        ErrorDetail detail = default;
        int status = Native.OrificeCoefficientFromLossF32(d, dO, k, out float output, ref detail);
        return status == 0 ? output : throw FluidFittingsException.From(status, in detail);
    }

}
