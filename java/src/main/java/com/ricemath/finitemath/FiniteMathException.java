package com.ricemath.finitemath;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/**
 * The C library rejected an input. The exception has the error kind and the fields of the error detail of the
 * library. No status code of the library is given back as a number.
 */
public final class FiniteMathException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error kind. */
    private final ErrorKind kind;
    /** The name of the Java method that failed. */
    private final String function;
    /** The place of the argument, or -1. */
    private final int position;
    /** The name of the input. */
    private final String field;
    /** The reason text. */
    private final String reason;
    /** The expected, found and index counts. */
    private final long[] counts;
    /** The expected and found values. */
    private final double[] values;
    /** The bit mask of the detail fields that are set. */
    private final int set;

    FiniteMathException(ErrorKind kind, String function, int position, String field, String reason, int set,
            long[] counts, double[] values) {
        super(function + ": " + kind + (field.isEmpty() ? "" : " (" + field + ")") + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.function = function;
        this.position = position;
        this.field = field;
        this.reason = reason;
        this.set = set;
        this.counts = counts.clone();
        this.values = values.clone();
    }

    /**
     * Returns the error kind.
     *
     * @return the kind of the error
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the Java name of the method that failed.
     *
     * @return the method name
     */
    public String function() {
        return function;
    }

    /**
     * Returns the 0-based place of the argument in the call of the C function, output pointers included.
     *
     * @return the place, or -1 when no argument applies
     */
    public int position() {
        return position;
    }

    /**
     * Returns the name of the input that the library names.
     *
     * @return the input name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason text of the library.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Returns the expected count, for example the expected array length.
     *
     * @return the count, or empty when the library did not set it
     */
    public OptionalLong expected() {
        return (set & 1) != 0 ? OptionalLong.of(counts[0]) : OptionalLong.empty();
    }

    /**
     * Returns the found count, for example the array length that was given.
     *
     * @return the count, or empty when the library did not set it
     */
    public OptionalLong found() {
        return (set & 2) != 0 ? OptionalLong.of(counts[1]) : OptionalLong.empty();
    }

    /**
     * Returns the index of the element that caused the error.
     *
     * @return the index, or empty when the library did not set it
     */
    public OptionalLong index() {
        return (set & 4) != 0 ? OptionalLong.of(counts[2]) : OptionalLong.empty();
    }

    /**
     * Returns the expected value.
     *
     * @return the value, or empty when the library did not set it
     */
    public OptionalDouble expectedValue() {
        return (set & 8) != 0 ? OptionalDouble.of(values[0]) : OptionalDouble.empty();
    }

    /**
     * Returns the value that was found.
     *
     * @return the value, or empty when the library did not set it
     */
    public OptionalDouble foundValue() {
        return (set & 16) != 0 ? OptionalDouble.of(values[1]) : OptionalDouble.empty();
    }
}
