package com.ricemath.finitemath;

/** Checks that rejected input gives an exception with the kind and the detail fields. */
public final class ErrorTest {
    private ErrorTest() {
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
        FiniteMathException e = expect(() -> FiniteMath.fv(-1.0, 10, -100, 0, When.END));
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind of fv(rate -1): " + e.kind());
        check(e.field().equals("rate"), "field of fv(rate -1): " + e.field());
        check(e.position() == 0, "position of fv(rate -1): " + e.position());
        check(e.function().equals("fv") && e.getMessage().contains("rate"), "message: " + e.getMessage());

        e = expect(() -> FiniteMath.fv(0.05f, Float.NaN, -100f, 0f, When.BEGIN));
        check(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("nper"), "float form: " + e.getMessage());

        e = expect(() -> FiniteMath.add(2, 2, new double[3], new double[4]));
        check(e.kind() == ErrorKind.LENGTH_MISMATCH, "length kind");
        check(e.field().equals("a") && e.expected().getAsLong() == 4 && e.found().getAsLong() == 3, "length fields");

        e = expect(() -> FiniteMath.inverse(2, new double[] {1, 2, 2, 4}));
        check(e.kind() == ErrorKind.SINGULAR, "singular kind: " + e.kind());

        e = expect(() -> FiniteMath.schedule(0.01, -1, 100.0));
        check(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("nper"), "nper out of range");

        e = expect(() -> FiniteMath.schedule(0.01, 0, 100.0));
        check(e.kind() == ErrorKind.INVALID_INPUT, "nper 0: " + e.getMessage());

        e = expect(() -> FiniteMath.npv(0.1, new double[0]));
        check(e.kind() == ErrorKind.INVALID_INPUT || e.kind() == ErrorKind.NULL_POINTER, "empty npv: " + e.kind());

        boolean npe = false;
        try {
            FiniteMath.fv(0.01, 10, -1, 0, null);
        } catch (NullPointerException ex) {
            npe = true;
        }
        check(npe, "null when");

        // The process goes on after an error: a valid call still works.
        double fv = FiniteMath.fv(0.0, 0, -100.0, -100.0, When.END);
        check(fv == 100.0, "fv after error: " + fv);
        Period[] table = FiniteMath.schedule(0.01, 12, 1000.0);
        check(table.length == 12 && table[0].number() == 1 && Math.abs(table[11].balance()) < 1e-9, "schedule");
        check(!FiniteMath.version().isEmpty(), "version");
        System.out.println("ErrorTest ok");
    }
}
