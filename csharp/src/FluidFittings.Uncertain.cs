// Overloads for numbers with an uncertainty. The plain methods are in FluidFittings.cs and do not change.
namespace RiceMath.FluidFittings;

public static partial class FluidFittings
{
    /// <summary>valve: Kv from Cv; m^3/h. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult CvToKvPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.CvToKvPropagate, ["cv"], value, stdDev, correlation);
    }

    /// <summary>valve: Kv from Cv; m^3/h. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult CvToKv(Measured cv)
    {
        return CvToKvPropagate([cv.Value], [cv.StdDev]);
    }

    /// <summary>valve: Cv from Kv; US gal/min. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult KvToCvPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.KvToCvPropagate, ["kv"], value, stdDev, correlation);
    }

    /// <summary>valve: Cv from Kv; US gal/min. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult KvToCv(Measured kv)
    {
        return KvToCvPropagate([kv.Value], [kv.StdDev]);
    }

    /// <summary>valve: Kv from K and the pipe diameter; m^3/h. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult KToKvPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.KToKvPropagate, ["k", "d"], value, stdDev, correlation);
    }

    /// <summary>valve: Kv from K and the pipe diameter; m^3/h. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult KToKv(Measured k, Measured d)
    {
        return KToKvPropagate([k.Value, d.Value], [k.StdDev, d.StdDev]);
    }

    /// <summary>valve: K from Kv and the pipe diameter; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult KvToKPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.KvToKPropagate, ["kv", "d"], value, stdDev, correlation);
    }

    /// <summary>valve: K from Kv and the pipe diameter; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult KvToK(Measured kv, Measured d)
    {
        return KvToKPropagate([kv.Value, d.Value], [kv.StdDev, d.StdDev]);
    }

    /// <summary>valve: Cv from K and the pipe diameter; US gal/min. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult KToCvPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.KToCvPropagate, ["k", "d"], value, stdDev, correlation);
    }

    /// <summary>valve: Cv from K and the pipe diameter; US gal/min. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult KToCv(Measured k, Measured d)
    {
        return KToCvPropagate([k.Value, d.Value], [k.StdDev, d.StdDev]);
    }

    /// <summary>valve: K from Cv and the pipe diameter; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult CvToKPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.CvToKPropagate, ["cv", "d"], value, stdDev, correlation);
    }

    /// <summary>valve: K from Cv and the pipe diameter; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult CvToK(Measured cv, Measured d)
    {
        return CvToKPropagate([cv.Value, d.Value], [cv.StdDev, d.StdDev]);
    }

    /// <summary>basis: K on a new diameter basis; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult ChangeKBasisPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.ChangeKBasisPropagate, ["k1", "d1", "d2"], value, stdDev, correlation);
    }

    /// <summary>basis: K on a new diameter basis; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult ChangeKBasis(Measured k1, Measured d1, Measured d2)
    {
        return ChangeKBasisPropagate([k1.Value, d1.Value, d2.Value], [k1.StdDev, d1.StdDev, d2.StdDev]);
    }

    /// <summary>basis: Pressure drop from K, density and velocity; Pa. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult PressureDropPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.PressureDropPropagate, ["k", "rho", "v"], value, stdDev, correlation);
    }

    /// <summary>basis: Pressure drop from K, density and velocity; Pa. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult PressureDrop(Measured k, Measured rho, Measured v)
    {
        return PressureDropPropagate([k.Value, rho.Value, v.Value], [k.StdDev, rho.StdDev, v.StdDev]);
    }

    /// <summary>basis: K from pressure drop, density and velocity; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult KFromPressureDropPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.KFromPressureDropPropagate, ["dp", "rho", "v"], value, stdDev, correlation);
    }

    /// <summary>basis: K from pressure drop, density and velocity; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult KFromPressureDrop(Measured dp, Measured rho, Measured v)
    {
        return KFromPressureDropPropagate([dp.Value, rho.Value, v.Value], [dp.StdDev, rho.StdDev, v.StdDev]);
    }

    /// <summary>expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult ExpansionSuddenPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.ExpansionSuddenPropagate, ["d1", "d2"], value, stdDev, correlation);
    }

    /// <summary>expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult ExpansionSudden(Measured d1, Measured d2)
    {
        return ExpansionSuddenPropagate([d1.Value, d2.Value], [d1.StdDev, d2.StdDev]);
    }

    /// <summary>entrance: K of a rounded entrance; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult EntranceRoundedPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.EntranceRoundedPropagate, ["d", "rc"], value, stdDev, correlation);
    }

    /// <summary>entrance: K of a rounded entrance; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult EntranceRounded(Measured d, Measured rc)
    {
        return EntranceRoundedPropagate([d.Value, rc.Value], [d.StdDev, rc.StdDev]);
    }

    /// <summary>entrance: K of an angled entrance; dimensionless K. The angle is in degrees. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult EntranceAngledPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.EntranceAngledPropagate, ["angle"], value, stdDev, correlation);
    }

    /// <summary>entrance: K of an angled entrance; dimensionless K. The angle is in degrees. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult EntranceAngled(Measured angle)
    {
        return EntranceAngledPropagate([angle.Value], [angle.StdDev]);
    }

    /// <summary>entrance: K of a beveled entrance; dimensionless K. The angle is in degrees. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult EntranceBeveledPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.EntranceBeveledPropagate, ["d", "l", "angle"], value, stdDev, correlation);
    }

    /// <summary>entrance: K of a beveled entrance; dimensionless K. The angle is in degrees. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult EntranceBeveled(Measured d, Measured l, Measured angle)
    {
        return EntranceBeveledPropagate([d.Value, l.Value, angle.Value], [d.StdDev, l.StdDev, angle.StdDev]);
    }

    /// <summary>entrance: K of an entrance with a protruding pipe; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult EntranceDistancePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.EntranceDistancePropagate, ["d", "t"], value, stdDev, correlation);
    }

    /// <summary>entrance: K of an entrance with a protruding pipe; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult EntranceDistance(Measured d, Measured t)
    {
        return EntranceDistancePropagate([d.Value, t.Value], [d.StdDev, t.StdDev]);
    }

    /// <summary>contraction: K of a sudden contraction; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult ContractionSuddenPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.ContractionSuddenPropagate, ["d1", "d2"], value, stdDev, correlation);
    }

    /// <summary>contraction: K of a sudden contraction; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult ContractionSudden(Measured d1, Measured d2)
    {
        return ContractionSuddenPropagate([d1.Value, d2.Value], [d1.StdDev, d2.StdDev]);
    }

    /// <summary>contraction: K of a rounded contraction; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult ContractionRoundedPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.ContractionRoundedPropagate, ["d1", "d2", "rc"], value, stdDev, correlation);
    }

    /// <summary>contraction: K of a rounded contraction; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult ContractionRounded(Measured d1, Measured d2, Measured rc)
    {
        return ContractionRoundedPropagate([d1.Value, d2.Value, rc.Value], [d1.StdDev, d2.StdDev, rc.StdDev]);
    }

    /// <summary>contraction: K of a conical contraction; dimensionless K. The angle is in degrees. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult ContractionConicalPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.ContractionConicalPropagate, ["d1", "d2", "angle", "fd"], value, stdDev, correlation);
    }

    /// <summary>contraction: K of a conical contraction; dimensionless K. The angle is in degrees. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult ContractionConical(Measured d1, Measured d2, Measured angle, Measured fd)
    {
        return ContractionConicalPropagate([d1.Value, d2.Value, angle.Value, fd.Value], [d1.StdDev, d2.StdDev, angle.StdDev, fd.StdDev]);
    }

    /// <summary>diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult DiffuserConicalPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.DiffuserConicalPropagate, ["d1", "d2", "angle", "fd"], value, stdDev, correlation);
    }

    /// <summary>diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult DiffuserConical(Measured d1, Measured d2, Measured angle, Measured fd)
    {
        return DiffuserConicalPropagate([d1.Value, d2.Value, angle.Value, fd.Value], [d1.StdDev, d2.StdDev, angle.StdDev, fd.StdDev]);
    }

    /// <summary>bend: K of a rounded bend; dimensionless K. The angle is in degrees. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult BendRoundedPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.BendRoundedPropagate, ["d", "rc", "angle", "fd"], value, stdDev, correlation);
    }

    /// <summary>bend: K of a rounded bend; dimensionless K. The angle is in degrees. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult BendRounded(Measured d, Measured rc, Measured angle, Measured fd)
    {
        return BendRoundedPropagate([d.Value, rc.Value, angle.Value, fd.Value], [d.StdDev, rc.StdDev, angle.StdDev, fd.StdDev]);
    }

    /// <summary>bend: K of a miter bend; dimensionless K. The angle is in degrees. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult BendMiterPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.BendMiterPropagate, ["angle"], value, stdDev, correlation);
    }

    /// <summary>bend: K of a miter bend; dimensionless K. The angle is in degrees. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult BendMiter(Measured angle)
    {
        return BendMiterPropagate([angle.Value], [angle.StdDev]);
    }

    /// <summary>orifice: Expansibility of an orifice plate; dimensionless epsilon. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult OrificeExpansibilityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.OrificeExpansibilityPropagate, ["d", "dO", "p1", "p2", "kappa"], value, stdDev, correlation);
    }

    /// <summary>orifice: Expansibility of an orifice plate; dimensionless epsilon. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult OrificeExpansibility(Measured d, Measured dO, Measured p1, Measured p2, Measured kappa)
    {
        return OrificeExpansibilityPropagate([d.Value, dO.Value, p1.Value, p2.Value, kappa.Value], [d.StdDev, dO.StdDev, p1.StdDev, p2.StdDev, kappa.StdDev]);
    }

    /// <summary>orifice: Permanent pressure loss of an orifice plate; Pa. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult OrificePressureLossPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.OrificePressureLossPropagate, ["d", "dO", "c", "dp"], value, stdDev, correlation);
    }

    /// <summary>orifice: Permanent pressure loss of an orifice plate; Pa. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult OrificePressureLoss(Measured d, Measured dO, Measured c, Measured dp)
    {
        return OrificePressureLossPropagate([d.Value, dO.Value, c.Value, dp.Value], [d.StdDev, dO.StdDev, c.StdDev, dp.StdDev]);
    }

    /// <summary>orifice: Loss coefficient of an orifice plate; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult OrificeLossCoefficientPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.OrificeLossCoefficientPropagate, ["d", "dO", "c"], value, stdDev, correlation);
    }

    /// <summary>orifice: Loss coefficient of an orifice plate; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult OrificeLossCoefficient(Measured d, Measured dO, Measured c)
    {
        return OrificeLossCoefficientPropagate([d.Value, dO.Value, c.Value], [d.StdDev, dO.StdDev, c.StdDev]);
    }

    /// <summary>nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult Isa1932NozzleCoefficientPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.Isa1932NozzleCoefficientPropagate, ["d", "dO", "reD"], value, stdDev, correlation);
    }

    /// <summary>nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult Isa1932NozzleCoefficient(Measured d, Measured dO, Measured reD)
    {
        return Isa1932NozzleCoefficientPropagate([d.Value, dO.Value, reD.Value], [d.StdDev, dO.StdDev, reD.StdDev]);
    }

    /// <summary>nozzle: Discharge coefficient of a long radius nozzle; dimensionless C. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult LongRadiusNozzleCoefficientPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.LongRadiusNozzleCoefficientPropagate, ["d", "dO", "reD"], value, stdDev, correlation);
    }

    /// <summary>nozzle: Discharge coefficient of a long radius nozzle; dimensionless C. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult LongRadiusNozzleCoefficient(Measured d, Measured dO, Measured reD)
    {
        return LongRadiusNozzleCoefficientPropagate([d.Value, dO.Value, reD.Value], [d.StdDev, dO.StdDev, reD.StdDev]);
    }

    /// <summary>nozzle: Discharge coefficient of a venturi nozzle; dimensionless C. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult VenturiNozzleCoefficientPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.VenturiNozzleCoefficientPropagate, ["d", "dO"], value, stdDev, correlation);
    }

    /// <summary>nozzle: Discharge coefficient of a venturi nozzle; dimensionless C. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult VenturiNozzleCoefficient(Measured d, Measured dO)
    {
        return VenturiNozzleCoefficientPropagate([d.Value, dO.Value], [d.StdDev, dO.StdDev]);
    }

    /// <summary>nozzle: Expansibility of a nozzle; dimensionless epsilon. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult NozzleExpansibilityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.NozzleExpansibilityPropagate, ["d", "dO", "p1", "p2", "kappa"], value, stdDev, correlation);
    }

    /// <summary>nozzle: Expansibility of a nozzle; dimensionless epsilon. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult NozzleExpansibility(Measured d, Measured dO, Measured p1, Measured p2, Measured kappa)
    {
        return NozzleExpansibilityPropagate([d.Value, dO.Value, p1.Value, p2.Value, kappa.Value], [d.StdDev, dO.StdDev, p1.StdDev, p2.StdDev, kappa.StdDev]);
    }

    /// <summary>orifice: Discharge coefficient of an orifice plate; dimensionless C. taps is 0 (corner), 1 (flange) or 2 (D and D/2). Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult OrificeCoefficientPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, Taps taps, ReadOnlySpan<double> correlation = default)
    {
        return Propagate((double[] v, double[] s, double[]? c, out double ov, out double os, out int n, double[] g, ref ErrorDetail d) => Native.OrificeCoefficientPropagate(v, s, (int)taps, c, out ov, out os, out n, g, ref d), ["d", "dO", "reD"], value, stdDev, correlation);
    }

    /// <summary>orifice: Discharge coefficient of an orifice plate; dimensionless C. taps is 0 (corner), 1 (flange) or 2 (D and D/2). Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult OrificeCoefficient(Measured d, Measured dO, Measured reD, Taps taps)
    {
        return OrificeCoefficientPropagate([d.Value, dO.Value, reD.Value], [d.StdDev, dO.StdDev, reD.StdDev], taps);
    }

    /// <summary>flow: Mass flow of a meter from the pressure difference; kg/s. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult MassFlowPropagate(Meter meter, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate((double[] v, double[] s, double[]? c, out double ov, out double os, out int n, double[] g, ref ErrorDetail d) => Native.MassFlowPropagate((int)meter, v, s, c, out ov, out os, out n, g, ref d), ["d", "dO", "dp", "rho", "mu", "epsilon"], value, stdDev, correlation);
    }

    /// <summary>flow: Mass flow of a meter from the pressure difference; kg/s. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult MassFlow(Meter meter, Measured d, Measured dO, Measured dp, Measured rho, Measured mu, Measured epsilon)
    {
        return MassFlowPropagate(meter, [d.Value, dO.Value, dp.Value, rho.Value, mu.Value, epsilon.Value], [d.StdDev, dO.StdDev, dp.StdDev, rho.StdDev, mu.StdDev, epsilon.StdDev]);
    }

    /// <summary>flow: Pressure difference of a meter from the mass flow; Pa. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult DifferentialPressurePropagate(Meter meter, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate((double[] v, double[] s, double[]? c, out double ov, out double os, out int n, double[] g, ref ErrorDetail d) => Native.DifferentialPressurePropagate((int)meter, v, s, c, out ov, out os, out n, g, ref d), ["d", "dO", "qm", "rho", "mu", "epsilon"], value, stdDev, correlation);
    }

    /// <summary>flow: Pressure difference of a meter from the mass flow; Pa. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*). Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult DifferentialPressure(Meter meter, Measured d, Measured dO, Measured qm, Measured rho, Measured mu, Measured epsilon)
    {
        return DifferentialPressurePropagate(meter, [d.Value, dO.Value, qm.Value, rho.Value, mu.Value, epsilon.Value], [d.StdDev, dO.StdDev, qm.StdDev, rho.StdDev, mu.StdDev, epsilon.StdDev]);
    }

    /// <summary>contraction: K of contraction beveled; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult ContractionBeveledPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.ContractionBeveledPropagate, ["d1", "d2", "l", "angle"], value, stdDev, correlation);
    }

    /// <summary>contraction: K of contraction beveled; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult ContractionBeveled(Measured d1, Measured d2, Measured l, Measured angle)
    {
        return ContractionBeveledPropagate([d1.Value, d2.Value, l.Value, angle.Value], [d1.StdDev, d2.StdDev, l.StdDev, angle.StdDev]);
    }

    /// <summary>diffuser: K of diffuser curved; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult DiffuserCurvedPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.DiffuserCurvedPropagate, ["d1", "d2", "l"], value, stdDev, correlation);
    }

    /// <summary>diffuser: K of diffuser curved; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult DiffuserCurved(Measured d1, Measured d2, Measured l)
    {
        return DiffuserCurvedPropagate([d1.Value, d2.Value, l.Value], [d1.StdDev, d2.StdDev, l.StdDev]);
    }

    /// <summary>diffuser: K of diffuser pipe reducer; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult DiffuserPipeReducerPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.DiffuserPipeReducerPropagate, ["d1", "d2", "l", "fd1", "fd2"], value, stdDev, correlation);
    }

    /// <summary>diffuser: K of diffuser pipe reducer; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult DiffuserPipeReducer(Measured d1, Measured d2, Measured l, Measured fd1, Measured fd2)
    {
        return DiffuserPipeReducerPropagate([d1.Value, d2.Value, l.Value, fd1.Value, fd2.Value], [d1.StdDev, d2.StdDev, l.StdDev, fd1.StdDev, fd2.StdDev]);
    }

    /// <summary>entrance: K of entrance beveled orifice; dimensionless K. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult EntranceBeveledOrificePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.EntranceBeveledOrificePropagate, ["d", "dO", "l", "angle"], value, stdDev, correlation);
    }

    /// <summary>entrance: K of entrance beveled orifice; dimensionless K. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult EntranceBeveledOrifice(Measured d, Measured dO, Measured l, Measured angle)
    {
        return EntranceBeveledOrificePropagate([d.Value, dO.Value, l.Value, angle.Value], [d.StdDev, dO.StdDev, l.StdDev, angle.StdDev]);
    }

    /// <summary>orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult OrificeQuarterCircleCoefficientPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.OrificeQuarterCircleCoefficientPropagate, ["d", "dO"], value, stdDev, correlation);
    }

    /// <summary>orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult OrificeQuarterCircleCoefficient(Measured d, Measured dO)
    {
        return OrificeQuarterCircleCoefficientPropagate([d.Value, dO.Value], [d.StdDev, dO.StdDev]);
    }

    /// <summary>orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. Propagates standard deviations with an optional correlation matrix (row-major, empty for the identity).</summary>
    public static UncertainResult OrificeCoefficientFromLossPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation = default)
    {
        return Propagate(Native.OrificeCoefficientFromLossPropagate, ["d", "dO", "k"], value, stdDev, correlation);
    }

    /// <summary>orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. Measured inputs; the plain overloads are unchanged.</summary>
    public static UncertainResult OrificeCoefficientFromLoss(Measured d, Measured dO, Measured k)
    {
        return OrificeCoefficientFromLossPropagate([d.Value, dO.Value, k.Value], [d.StdDev, dO.StdDev, k.StdDev]);
    }
}
