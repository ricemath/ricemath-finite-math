package com.ricemath.finitemath;

import java.util.List;

/** Checks the measured input, the uncertainty result and the new error kinds. */
public final class MeasuredTest {
    private MeasuredTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAILED: " + what);
            System.exit(1);
        }
    }

    private static FiniteMathException expect(Runnable call) {
        try {
            call.run();
        } catch (FiniteMathException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Measured m = new Measured(1.5, 0.25);
        check(m.value() == 1.5 && m.stdDev() == 0.25, "preserve measured inputs");
        check(new Measured(1.5, -0.0).stdDev() == 0.0, "negative zero accepted");

        double x = -0.0;
        Measured e = Measured.exact(x);
        check(Double.doubleToRawLongBits(e.value()) == Double.doubleToRawLongBits(x) && e.stdDev() == 0.0, "exact");
        check(Double.isNaN(Measured.exact(Double.NaN).value()), "exact NaN value");

        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            FiniteMathException ex = expect(() -> new Measured(1.0, bad));
            check(ex.kind() == ErrorKind.INVALID_STD_DEV && ex.field().equals("std_dev"), "bad std_dev " + bad);
            check(ex.getMessage().contains("std_dev"), "message names std_dev");
        }
        check(ErrorKind.of(16) == ErrorKind.INVALID_STD_DEV, "code 16");

        UncertainResult r = UncertainResult.of(2.0, 0.5, new double[] {1.0, 2.0},
                List.of(new UncertaintyWarning(UncertaintyWarning.NEAR_LIMIT, "rate")));
        check(r.isAvailable() && r.value() == 2.0 && r.stdDev() == 0.5, "available numbers");
        check(r.gradient().length == 2 && r.gradient()[1] == 2.0, "gradient");
        r.gradient()[0] = 9.0;
        check(r.gradient()[0] == 1.0, "gradient copy");
        check(r.warnings().get(0).kind().equals("near_limit") && r.warnings().get(0).input().equals("rate"),
                "warning fields");
        check(r.toString().contains("near_limit") && r.toString().contains("rate"), "toString: " + r);

        UncertainResult u = UncertainResult.unavailable("no value", List.of());
        check(!u.isAvailable(), "unavailable flag");
        FiniteMathException ex = expect(u::value);
        check(ex.kind() == ErrorKind.UNAVAILABLE_OUTPUT && ex.reason().equals("no value"), "unavailable value");
        check(expect(u::stdDev).kind() == ErrorKind.UNAVAILABLE_OUTPUT, "unavailable std dev");
        check(expect(u::gradient).kind() == ErrorKind.UNAVAILABLE_OUTPUT, "unavailable gradient");
        check(u.toString().contains("no value"), "unavailable toString");
        System.out.println("MeasuredTest ok");
    }
}
