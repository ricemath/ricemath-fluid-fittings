package com.ricemath.fluidfittings;

/** Where the pressure taps of an orifice plate are. */
public enum Taps {
    /** Corner taps. */
    CORNER(0),
    /** Flange taps. */
    FLANGE(1),
    /** Taps at D and D/2. */
    D_AND_HALF_D(2);

    private final int code;

    Taps(int code) {
        this.code = code;
    }

    int code() {
        return code;
    }
}
