package com.ricemath.finitemath;

/** The kind of an error that the C library reports. */
public enum ErrorKind {
    /** An input is not valid, for example not finite or out of its range. */
    INVALID_INPUT(1),
    /** An array has the wrong length. */
    LENGTH_MISMATCH(2),
    /** The matrix is singular, so it has no inverse. */
    SINGULAR(3),
    /** The result is not a finite value. */
    NO_VALUE(4),
    /** The search for a solution found none. */
    NO_SOLUTION(5),
    /** A null pointer was passed. */
    NULL_POINTER(6),
    /** The core calculation stopped with a panic. */
    PANIC(7),
    /** The core reported an error that the library does not know. */
    UNKNOWN_ERROR(8),
    /** A standard deviation is negative, infinite or NaN. */
    INVALID_STD_DEV(16),
    /** An output of an uncertainty result is not available. */
    UNAVAILABLE_OUTPUT(17);

    final int code;

    ErrorKind(int code) {
        this.code = code;
    }

    static ErrorKind of(int code) {
        for (ErrorKind kind : values()) {
            if (kind.code == code) {
                return kind;
            }
        }
        return UNKNOWN_ERROR;
    }
}
