package com.ricemath.fluidfittings;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;

/** The error that a method throws when the C library rejects a call. */
public final class FluidFittingsException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    static final long DETAIL_SIZE = 208;

    /** The decoded kind of failure. */
    private final ErrorKind kind;
    /** The zero-based argument position, or -1 when absent. */
    private final int argumentPosition;
    /** The C detail flags identifying valid numeric fields. */
    private final int set;
    /** The expected count or size. */
    private final long expected;
    /** The observed count or size. */
    private final long found;
    /** The element index associated with the failure. */
    private final long index;
    /** The expected numeric value. */
    private final double expectedValue;
    /** The observed numeric value. */
    private final double foundValue;
    /** The core argument name. */
    private final String field;
    /** The reason reported by the C library. */
    private final String reason;

    private FluidFittingsException(ErrorKind kind, int argumentPosition, int set, long[] counts,
            double[] values, String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.argumentPosition = argumentPosition;
        this.set = set;
        this.expected = counts[0];
        this.found = counts[1];
        this.index = counts[2];
        this.expectedValue = values[0];
        this.foundValue = values[1];
        this.field = field;
        this.reason = reason;
    }

    static FluidFittingsException fromDetail(int status, MemorySegment d) {
        long[] counts = {d.get(ValueLayout.JAVA_LONG, 8), d.get(ValueLayout.JAVA_LONG, 16),
            d.get(ValueLayout.JAVA_LONG, 24)};
        double[] values = {d.get(ValueLayout.JAVA_DOUBLE, 32), d.get(ValueLayout.JAVA_DOUBLE, 40)};
        return new FluidFittingsException(ErrorKind.of(status), (status >> 8) - 1,
                d.get(ValueLayout.JAVA_INT, 4), counts, values, text(d, 48, 32), text(d, 80, 128));
    }

    static FluidFittingsException binding(ErrorKind kind, String field, String reason) {
        return new FluidFittingsException(kind, -1, 0, new long[3],
                new double[] {Double.NaN, Double.NaN}, field, reason);
    }

    private static String text(MemorySegment d, long offset, int size) {
        byte[] bytes = new byte[size];
        MemorySegment.copy(d, ValueLayout.JAVA_BYTE, offset, bytes, 0, size);
        int n = 0;
        while (n < size && bytes[n] != 0) {
            n++;
        }
        return new String(bytes, 0, n, StandardCharsets.UTF_8);
    }

    /**
     * Gives the kind of the error.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the 0-based position of the named argument.
     *
     * @return the position, or -1 when no argument is named
     */
    public int argumentPosition() {
        return argumentPosition;
    }

    /**
     * Gives the core name of the argument.
     *
     * @return the name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Gives the reason.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives an expected count or size.
     *
     * @return the count, valid only when {@link #hasExpected()} is true
     */
    public long expected() {
        return expected;
    }

    /**
     * Tells if {@link #expected()} is valid.
     *
     * @return true when valid
     */
    public boolean hasExpected() {
        return (set & 1) != 0;
    }

    /**
     * Gives a found count or size.
     *
     * @return the count, valid only when {@link #hasFound()} is true
     */
    public long found() {
        return found;
    }

    /**
     * Tells if {@link #found()} is valid.
     *
     * @return true when valid
     */
    public boolean hasFound() {
        return (set & 2) != 0;
    }

    /**
     * Gives a position.
     *
     * @return the position, valid only when {@link #hasIndex()} is true
     */
    public long index() {
        return index;
    }

    /**
     * Tells if {@link #index()} is valid.
     *
     * @return true when valid
     */
    public boolean hasIndex() {
        return (set & 4) != 0;
    }

    /**
     * Gives an expected value.
     *
     * @return the value, valid only when {@link #hasExpectedValue()} is true
     */
    public double expectedValue() {
        return expectedValue;
    }

    /**
     * Tells if {@link #expectedValue()} is valid.
     *
     * @return true when valid
     */
    public boolean hasExpectedValue() {
        return (set & 8) != 0;
    }

    /**
     * Gives a found value.
     *
     * @return the value, valid only when {@link #hasFoundValue()} is true
     */
    public double foundValue() {
        return foundValue;
    }

    /**
     * Tells if {@link #foundValue()} is valid.
     *
     * @return true when valid
     */
    public boolean hasFoundValue() {
        return (set & 16) != 0;
    }
}
