package com.ricemath.finitemath;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Checks the measured overloads and the Propagate methods against the reference file and the model of the sum. */
public final class PropagateTest {
    private static int warnings;

    private PropagateTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAILED: " + what);
            System.exit(1);
        }
    }

    private static boolean near(double a, double b) {
        return Math.abs(a - b) <= 1e-9 * Math.max(1.0, Math.abs(b));
    }

    private static double[] numbers(String text) {
        String[] parts = text.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < out.length; i++) {
            out[i] = Double.parseDouble(parts[i]);
        }
        return out;
    }

    private static long extra(String text, String key) {
        for (String part : text.split(",")) {
            if (part.startsWith(key + "=")) {
                return Long.parseLong(part.substring(key.length() + 1));
            }
        }
        return 0;
    }

    private static Measured[] measured(double[] v, double[] s) {
        Measured[] m = new Measured[v.length];
        for (int i = 0; i < m.length; i++) {
            m[i] = new Measured(v[i], s[i]);
        }
        return m;
    }

    /** One reference row through the Propagate method, the measured overload and the plain call. */
    private static void replay(String fn, String ex, double[] v, double[] s) {
        When when = extra(ex, "when") == 1 ? When.BEGIN : When.END;
        long per = extra(ex, "per");
        long m = extra(ex, "m");
        long life = extra(ex, "life");
        long period = extra(ex, "period");
        Measured[] x = measured(v, s);
        UncertainResult p;
        UncertainResult o;
        double plain;
        switch (fn) {
            case "simple_interest" -> {
                p = FiniteMath.simpleInterestPropagate(v, s, null);
                o = FiniteMath.simpleInterest(x[0], x[1], x[2]);
                plain = FiniteMath.simpleInterest(v[0], v[1], v[2]);
            }
            case "compound_amount" -> {
                p = FiniteMath.compoundAmountPropagate(v, s, null, m);
                o = FiniteMath.compoundAmount(x[0], x[1], m, x[2]);
                plain = FiniteMath.compoundAmount(v[0], v[1], m, v[2]);
            }
            case "continuous_amount" -> {
                p = FiniteMath.continuousAmountPropagate(v, s, null);
                o = FiniteMath.continuousAmount(x[0], x[1], x[2]);
                plain = FiniteMath.continuousAmount(v[0], v[1], v[2]);
            }
            case "effective_rate" -> {
                p = FiniteMath.effectiveRatePropagate(v, s, null, m);
                o = FiniteMath.effectiveRate(x[0], m);
                plain = FiniteMath.effectiveRate(v[0], m);
            }
            case "nominal_rate" -> {
                p = FiniteMath.nominalRatePropagate(v, s, null, m);
                o = FiniteMath.nominalRate(x[0], m);
                plain = FiniteMath.nominalRate(v[0], m);
            }
            case "time_to_multiple" -> {
                p = FiniteMath.timeToMultiplePropagate(v, s, null);
                o = FiniteMath.timeToMultiple(x[0], x[1]);
                plain = FiniteMath.timeToMultiple(v[0], v[1]);
            }
            case "fv" -> {
                p = FiniteMath.fvPropagate(v, s, null, when);
                o = FiniteMath.fv(x[0], x[1], x[2], x[3], when);
                plain = FiniteMath.fv(v[0], v[1], v[2], v[3], when);
            }
            case "pv" -> {
                p = FiniteMath.pvPropagate(v, s, null, when);
                o = FiniteMath.pv(x[0], x[1], x[2], x[3], when);
                plain = FiniteMath.pv(v[0], v[1], v[2], v[3], when);
            }
            case "pmt" -> {
                p = FiniteMath.pmtPropagate(v, s, null, when);
                o = FiniteMath.pmt(x[0], x[1], x[2], x[3], when);
                plain = FiniteMath.pmt(v[0], v[1], v[2], v[3], when);
            }
            case "nper" -> {
                p = FiniteMath.nperPropagate(v, s, null, when);
                o = FiniteMath.nper(x[0], x[1], x[2], x[3], when);
                plain = FiniteMath.nper(v[0], v[1], v[2], v[3], when);
            }
            case "rate" -> {
                p = FiniteMath.ratePropagate(v, s, null, when);
                o = FiniteMath.rate(x[0], x[1], x[2], x[3], when);
                plain = FiniteMath.rate(v[0], v[1], v[2], v[3], when);
            }
            case "ipmt" -> {
                p = FiniteMath.ipmtPropagate(v, s, null, per, when);
                o = FiniteMath.ipmt(x[0], per, x[1], x[2], x[3], when);
                plain = FiniteMath.ipmt(v[0], per, v[1], v[2], v[3], when);
            }
            case "ppmt" -> {
                p = FiniteMath.ppmtPropagate(v, s, null, per, when);
                o = FiniteMath.ppmt(x[0], per, x[1], x[2], x[3], when);
                plain = FiniteMath.ppmt(v[0], per, v[1], v[2], v[3], when);
            }
            case "sum_of_years_digits" -> {
                p = FiniteMath.sumOfYearsDigitsPropagate(v, s, null, life, period);
                o = FiniteMath.sumOfYearsDigits(x[0], x[1], life, period);
                plain = FiniteMath.sumOfYearsDigits(v[0], v[1], life, period);
            }
            default -> throw new AssertionError("unknown reference function " + fn);
        }
        check(p.equals(o), fn + ": overload equals Propagate");
        check(Double.doubleToRawLongBits(p.value()) == Double.doubleToRawLongBits(plain), fn + ": nominal bits");
    }

    private static void reference() throws IOException {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            String[] f = line.split("\t", -1);
            double[] v = numbers(f[2]);
            double[] s = numbers(f[3]);
            replay(f[0], f[1], v, s);
            rows++;
            // The reference values are compared on the Propagate result of the same row.
            double[] g = numbers(f[4]);
            UncertainResult r = run(f[0], f[1], v, s);
            check(near(r.stdDev(), Double.parseDouble(f[5])), f[0] + ": stdDev " + r.stdDev() + " vs " + f[5]);
            for (int i = 0; i < g.length; i++) {
                check(near(r.gradient()[i], g[i]), f[0] + ": gradient " + i);
            }
        }
        check(rows > 40, "rows replayed: " + rows);
    }

    private static UncertainResult run(String fn, String ex, double[] v, double[] s) {
        When when = extra(ex, "when") == 1 ? When.BEGIN : When.END;
        long per = extra(ex, "per");
        long m = extra(ex, "m");
        return switch (fn) {
            case "simple_interest" -> FiniteMath.simpleInterestPropagate(v, s, null);
            case "compound_amount" -> FiniteMath.compoundAmountPropagate(v, s, null, m);
            case "continuous_amount" -> FiniteMath.continuousAmountPropagate(v, s, null);
            case "effective_rate" -> FiniteMath.effectiveRatePropagate(v, s, null, m);
            case "nominal_rate" -> FiniteMath.nominalRatePropagate(v, s, null, m);
            case "time_to_multiple" -> FiniteMath.timeToMultiplePropagate(v, s, null);
            case "fv" -> FiniteMath.fvPropagate(v, s, null, when);
            case "pv" -> FiniteMath.pvPropagate(v, s, null, when);
            case "pmt" -> FiniteMath.pmtPropagate(v, s, null, when);
            case "nper" -> FiniteMath.nperPropagate(v, s, null, when);
            case "rate" -> FiniteMath.ratePropagate(v, s, null, when);
            case "ipmt" -> FiniteMath.ipmtPropagate(v, s, null, per, when);
            case "ppmt" -> FiniteMath.ppmtPropagate(v, s, null, per, when);
            default -> FiniteMath.sumOfYearsDigitsPropagate(v, s, null, extra(ex, "life"), extra(ex, "period"));
        };
    }

    private static void correlation() {
        double[] v = {1000.0, 0.05, 2.0};
        double[] s = {10.0, 0.01, 0.1};
        UncertainResult base = FiniteMath.simpleInterestPropagate(v, s, null);
        double[] g = base.gradient();
        double[] identity = {1, 0, 0, 0, 1, 0, 0, 0, 1};
        check(FiniteMath.simpleInterestPropagate(v, s, identity).equals(base), "identity equals omitted corr");
        double[] r = {1, 0.5, -0.25, 0.5, 1, 0.1, -0.25, 0.1, 1};
        double[] exactMask = {10.0, 0.0, 0.1};
        for (double[] sd : new double[][] {s, exactMask}) {
            double variance = 0;
            for (int i = 0; i < 3; i++) {
                for (int j = 0; j < 3; j++) {
                    variance += g[i] * g[j] * sd[i] * sd[j] * r[i * 3 + j];
                }
            }
            UncertainResult c = FiniteMath.simpleInterestPropagate(v, sd, r);
            check(near(c.stdDev(), Math.sqrt(variance)), "correlated variance " + c.stdDev());
        }
        UncertainResult exact = FiniteMath.simpleInterest(Measured.exact(1000.0), Measured.exact(0.05),
                Measured.exact(2.0));
        check(exact.stdDev() == 0.0 && exact.warnings().isEmpty(), "all exact gives zero stdDev");
        check(near(exact.gradient()[0], g[0]), "gradient for exact input");
    }

    private static void nearLimit() {
        warnings = 0;
        UncertainResult r = FiniteMath.fv(new Measured(-0.9, 0.06), Measured.exact(10), Measured.exact(100),
                Measured.exact(0), When.END);
        check(r.isAvailable() && !Double.isNaN(r.value()), "full result near a limit");
        check(r.warnings().size() == 1 && r.warnings().get(0).kind().equals("near_limit")
                && r.warnings().get(0).input().equals("rate"), "warning names near_limit and rate: " + r.warnings());
        check(r.toString().contains("near_limit(rate)"), "toString: " + r);
        check(warnings == 1, "exactly one WARNING record: " + warnings);
        FiniteMath.fv(new Measured(0.05, 0.001), Measured.exact(10), Measured.exact(100), Measured.exact(0),
                When.END);
        check(warnings == 1, "no record without a warning");
    }

    private static void errors() {
        try {
            FiniteMath.fv(new Measured(-1.5, 0.1), Measured.exact(10), Measured.exact(1), Measured.exact(0),
                    When.END);
            check(false, "out of range nominal must throw");
        } catch (FiniteMathException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            check(e.field() != null && !e.field().isEmpty() && !e.reason().isEmpty(), "field and reason");
        }
        try {
            FiniteMath.fvPropagate(new double[] {0.05}, new double[] {0.0}, null, When.END);
            check(false, "length must throw");
        } catch (FiniteMathException e) {
            check(e.kind() == ErrorKind.LENGTH_MISMATCH, "length kind " + e.kind());
        }
        try {
            FiniteMath.simpleInterestPropagate(new double[] {1, 2, 3}, new double[] {-1, 0, 0}, null);
            check(false, "bad std_dev must throw");
        } catch (FiniteMathException e) {
            check(e.kind() == ErrorKind.INVALID_STD_DEV && e.position() == 0, "std_dev kind " + e.kind());
        }
    }

    private static void seam() {
        // A seam of the cap in the double declining balance: the result must stay usable or say why not.
        List<UncertainResult> results = new ArrayList<>();
        try {
            FiniteMath.decliningBalance(Measured.exact(1000.0), new Measured(0.0, 1.0), 5, 2);
            check(false, "no available output must throw");
        } catch (FiniteMathException e) {
            check(e.kind() == ErrorKind.NO_VALUE, "no available output kind " + e.kind());
        }
        results.add(FiniteMath.doubleDecliningBalance(new Measured(1000.0, 5.0), new Measured(100.0, 2.0), 5, 4));
        for (UncertainResult r : results) {
            if (r.isAvailable()) {
                check(r.stdDev() >= 0.0 && r.gradient().length == 2, "available result is complete");
            } else {
                check(r.unavailableReason() != null && !r.warnings().isEmpty() || r.unavailableReason() != null,
                        "reason given");
                try {
                    r.value();
                    check(false, "reading unavailable output must throw");
                } catch (FiniteMathException e) {
                    check(e.kind() == ErrorKind.UNAVAILABLE_OUTPUT, "unavailable kind");
                }
            }
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws IOException when the reference file cannot be read
     */
    public static void main(String[] args) throws IOException {
        java.util.logging.Logger logger = java.util.logging.Logger.getLogger("com.ricemath.finitemath");
        logger.addHandler(new Handler() {
            @Override
            public void publish(LogRecord record) {
                if (record.getLevel() == Level.WARNING) {
                    warnings++;
                }
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        });
        logger.setUseParentHandlers(false);
        reference();
        correlation();
        nearLimit();
        errors();
        seam();
        System.out.println("PropagateTest ok");
    }
}
