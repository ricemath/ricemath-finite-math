package com.ricemath.finitemath;

import java.util.Arrays;
import java.util.List;
import java.util.Objects;

/**
 * The result of a call with measured inputs.
 *
 * @param value the value, or NaN when the output is not available
 * @param stdDev the standard deviation, or NaN when the output is not available
 * @param gradient the partial derivatives, or an empty array
 * @param warnings the warnings of the call
 * @param unavailableReason the reason when the output is not available, else null
 */
public record UncertainResult(double value, double stdDev, double[] gradient, List<UncertaintyWarning> warnings,
        String unavailableReason) {
    /** Copies the mutable parts. */
    public UncertainResult {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /**
     * Makes an available result.
     *
     * @param value the value
     * @param stdDev the standard deviation
     * @param gradient the partial derivatives
     * @param warnings the warnings
     * @return the result
     */
    public static UncertainResult of(double value, double stdDev, double[] gradient,
            List<UncertaintyWarning> warnings) {
        return new UncertainResult(value, stdDev, gradient, warnings, null);
    }

    /**
     * Makes a result whose outputs are not available.
     *
     * @param reason the reason
     * @param warnings the warnings
     * @return the result
     */
    public static UncertainResult unavailable(String reason, List<UncertaintyWarning> warnings) {
        return new UncertainResult(Double.NaN, Double.NaN, new double[0], warnings, reason);
    }

    /**
     * Tells if the outputs are available.
     *
     * @return true when the outputs can be read
     */
    public boolean isAvailable() {
        return unavailableReason == null;
    }

    private void require(String name) {
        if (unavailableReason != null) {
            throw new FiniteMathException(ErrorKind.UNAVAILABLE_OUTPUT, "UncertainResult." + name, -1, name,
                    unavailableReason, 0, new long[3], new double[2]);
        }
    }

    /**
     * Returns the value.
     *
     * @return the value
     * @throws FiniteMathException when the output is not available
     */
    @Override
    public double value() {
        require("value");
        return value;
    }

    /**
     * Returns the standard deviation.
     *
     * @return the standard deviation
     * @throws FiniteMathException when the output is not available
     */
    @Override
    public double stdDev() {
        require("std_dev");
        return stdDev;
    }

    /**
     * Returns a copy of the gradient.
     *
     * @return the partial derivatives
     * @throws FiniteMathException when the output is not available
     */
    @Override
    public double[] gradient() {
        require("gradient");
        return gradient.clone();
    }

    @Override
    public boolean equals(Object o) {
        return o instanceof UncertainResult r && Double.compare(value, r.value) == 0
                && Double.compare(stdDev, r.stdDev) == 0 && Arrays.equals(gradient, r.gradient)
                && warnings.equals(r.warnings) && Objects.equals(unavailableReason, r.unavailableReason);
    }

    @Override
    public int hashCode() {
        return Objects.hash(Double.hashCode(value), Double.hashCode(stdDev), Arrays.hashCode(gradient), warnings,
                unavailableReason);
    }

    @Override
    public String toString() {
        if (unavailableReason != null) {
            return "UncertainResult[unavailable: " + unavailableReason + ", warnings=" + warnings + "]";
        }
        return "UncertainResult[value=" + value + ", stdDev=" + stdDev + ", gradient=" + Arrays.toString(gradient)
                + ", warnings=" + warnings + "]";
    }
}
