package com.ricemath.fluidfittings;

/** The kind of flow meter. */
public enum Meter {
    /** Orifice plate with corner taps. */
    ORIFICE_CORNER(0),
    /** Orifice plate with flange taps. */
    ORIFICE_FLANGE(1),
    /** Orifice plate with D and D/2 taps. */
    ORIFICE_D_AND_HALF_D(2),
    /** ISA 1932 nozzle. */
    ISA_1932_NOZZLE(3),
    /** Long radius nozzle. */
    LONG_RADIUS_NOZZLE(4),
    /** Venturi nozzle. */
    VENTURI_NOZZLE(5);

    private final int code;

    Meter(int code) {
        this.code = code;
    }

    int code() {
        return code;
    }
}
