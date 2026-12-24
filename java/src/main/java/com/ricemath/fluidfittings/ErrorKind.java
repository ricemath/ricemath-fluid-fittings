package com.ricemath.fluidfittings;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** An argument is invalid. */
    INVALID_INPUT,
    /** The result is not a finite value. */
    NO_VALUE,
    /** An iteration did not converge. */
    NO_CONVERGENCE,
    /** A pointer that must not be null was null. */
    NULL_POINTER,
    /** The core call panicked. */
    PANIC,
    /** An output has no value; the result is unavailable. */
    UNAVAILABLE,
    /** An error that this version does not know. */
    UNKNOWN_ERROR;

    static ErrorKind of(int status) {
        return switch (status & 255) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NO_CONVERGENCE;
            case 4 -> NULL_POINTER;
            case 5 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
