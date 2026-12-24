package com.ricemath.finitemath;

/**
 * A measured input: a value with its standard deviation.
 *
 * @param value the measured value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new FiniteMathException(ErrorKind.INVALID_STD_DEV, "Measured", -1, "std_dev",
                    "std_dev must be finite and not negative", 16, new long[3], new double[] {0.0, stdDev});
        }
    }

    /**
     * Returns an input with no uncertainty. The value keeps its bits.
     *
     * @param x the exact value
     * @return the measured input with standard deviation zero
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
