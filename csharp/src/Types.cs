namespace RiceMath.FluidFittings;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An argument is invalid.</summary>
    InvalidInput = 1,

    /// <summary>The result is not a finite value.</summary>
    NoValue = 2,

    /// <summary>An iteration did not converge.</summary>
    NoConvergence = 3,

    /// <summary>The out pointer is null.</summary>
    NullPointer = 4,

    /// <summary>The core call panicked.</summary>
    Panic = 5,

    /// <summary>An error that this version does not know.</summary>
    UnknownError = 6,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    InvalidStdDev = 7,

    /// <summary>An output of a measured call has no value (a jump at a seam).</summary>
    Unavailable = 8,
}

/// <summary>The pressure taps of an orifice plate.</summary>
public enum Taps
{
    /// <summary>Corner taps.</summary>
    Corner = 0,

    /// <summary>Flange taps.</summary>
    Flange = 1,

    /// <summary>Taps at D and D/2.</summary>
    DAndHalfD = 2,
}

/// <summary>The kind of a flow meter.</summary>
public enum Meter
{
    /// <summary>Orifice plate with corner taps.</summary>
    OrificeCorner = 0,

    /// <summary>Orifice plate with flange taps.</summary>
    OrificeFlange = 1,

    /// <summary>Orifice plate with D and D/2 taps.</summary>
    OrificeDAndHalfD = 2,

    /// <summary>ISA 1932 nozzle.</summary>
    Isa1932Nozzle = 3,

    /// <summary>Long radius nozzle.</summary>
    LongRadiusNozzle = 4,

    /// <summary>Venturi nozzle.</summary>
    VenturiNozzle = 5,
}
