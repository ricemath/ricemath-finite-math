package com.ricemath.finitemath;

/**
 * A warning of an uncertainty result.
 *
 * @param kind the warning kind, for example {@code near_limit}
 * @param input the name of the affected input
 */
public record UncertaintyWarning(String kind, String input) {
    /** The kind of a result near a limit of the model. */
    public static final String NEAR_LIMIT = "near_limit";

    @Override
    public String toString() {
        return kind + "(" + input + ")";
    }
}
