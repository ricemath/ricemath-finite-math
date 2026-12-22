package com.ricemath.finitemath;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.TreeSet;

/** Replays the repository fixtures through the Java methods. Run from the repository root. */
public final class ReplayTest {
    private static final List<String> FAILURES = new ArrayList<>();
    private static final Set<String> SEEN = new TreeSet<>();

    private ReplayTest() {
    }

    private static double[] sl(double[] a, int from, int len) {
        return Arrays.copyOfRange(a, Math.min(from, a.length), Math.min(from + len, a.length));
    }

    private static float[] fl(double[] a) {
        float[] out = new float[a.length];
        for (int i = 0; i < a.length; i++) {
            out[i] = (float) a[i];
        }
        return out;
    }

    private static double[] wrap(double v) {
        return new double[] {v};
    }

    private static double[] wrap(float v) {
        return new double[] {v};
    }

    private static double[] wrap(boolean v) {
        return new double[] {v ? 1.0 : 0.0};
    }

    private static double[] wrap(double[] v) {
        return v;
    }

    private static double[] wrap(float[] v) {
        double[] out = new double[v.length];
        for (int i = 0; i < v.length; i++) {
            out[i] = v[i];
        }
        return out;
    }

    private static double[] rec(Period[] p, int number) {
        Period r = p[number - 1];
        return new double[] {r.payment(), r.interest(), r.principal(), r.balance()};
    }

    private static double[] rec(PeriodF32[] p, int number) {
        PeriodF32 r = p[number - 1];
        return new double[] {r.payment(), r.interest(), r.principal(), r.balance()};
    }

    private static double number(String text) {
        return switch (text.toLowerCase(Locale.ROOT)) {
            case "nan" -> Double.NaN;
            case "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY;
            case "-inf", "-infinity" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(text);
        };
    }

    private static double[] list(String text) {
        if (text.equals("-")) {
            return new double[0];
        }
        String[] parts = text.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            out[i] = number(parts[i]);
        }
        return out;
    }

    private static double[] dispatch(String key, double[] a, When when) {
        return switch (key) {
            case "f64:fv" -> wrap(FiniteMath.fv(a[0], a[1], a[2], a[3], when));
            case "f32:fv" -> wrap(FiniteMath.fv((float) a[0], (float) a[1], (float) a[2], (float) a[3], when));
            case "f64:pv" -> wrap(FiniteMath.pv(a[0], a[1], a[2], a[3], when));
            case "f32:pv" -> wrap(FiniteMath.pv((float) a[0], (float) a[1], (float) a[2], (float) a[3], when));
            case "f64:pmt" -> wrap(FiniteMath.pmt(a[0], a[1], a[2], a[3], when));
            case "f32:pmt" -> wrap(FiniteMath.pmt((float) a[0], (float) a[1], (float) a[2], (float) a[3], when));
            case "f64:nper" -> wrap(FiniteMath.nper(a[0], a[1], a[2], a[3], when));
            case "f32:nper" -> wrap(FiniteMath.nper((float) a[0], (float) a[1], (float) a[2], (float) a[3], when));
            case "f64:rate" -> wrap(FiniteMath.rate(a[0], a[1], a[2], a[3], when));
            case "f32:rate" -> wrap(FiniteMath.rate((float) a[0], (float) a[1], (float) a[2], (float) a[3], when));
            case "f64:ipmt" -> wrap(FiniteMath.ipmt(a[0], (long) a[1], a[2], a[3], a[4], when));
            case "f32:ipmt" -> wrap(FiniteMath.ipmt((float) a[0], (long) a[1], (float) a[2], (float) a[3], (float) a[4], when));
            case "f64:ppmt" -> wrap(FiniteMath.ppmt(a[0], (long) a[1], a[2], a[3], a[4], when));
            case "f32:ppmt" -> wrap(FiniteMath.ppmt((float) a[0], (long) a[1], (float) a[2], (float) a[3], (float) a[4], when));
            case "f64:simple_interest" -> wrap(FiniteMath.simpleInterest(a[0], a[1], a[2]));
            case "f32:simple_interest" -> wrap(FiniteMath.simpleInterest((float) a[0], (float) a[1], (float) a[2]));
            case "f64:compound_amount" -> wrap(FiniteMath.compoundAmount(a[0], a[1], (long) a[2], a[3]));
            case "f32:compound_amount" -> wrap(FiniteMath.compoundAmount((float) a[0], (float) a[1], (long) a[2], (float) a[3]));
            case "f64:continuous_amount" -> wrap(FiniteMath.continuousAmount(a[0], a[1], a[2]));
            case "f32:continuous_amount" -> wrap(FiniteMath.continuousAmount((float) a[0], (float) a[1], (float) a[2]));
            case "f64:effective_rate" -> wrap(FiniteMath.effectiveRate(a[0], (long) a[1]));
            case "f32:effective_rate" -> wrap(FiniteMath.effectiveRate((float) a[0], (long) a[1]));
            case "f64:nominal_rate" -> wrap(FiniteMath.nominalRate(a[0], (long) a[1]));
            case "f32:nominal_rate" -> wrap(FiniteMath.nominalRate((float) a[0], (long) a[1]));
            case "f64:time_to_multiple" -> wrap(FiniteMath.timeToMultiple(a[0], a[1]));
            case "f32:time_to_multiple" -> wrap(FiniteMath.timeToMultiple((float) a[0], (float) a[1]));
            case "f64:annuity_pv" -> wrap(FiniteMath.annuityPv(a[0], a[1], a[2], when));
            case "f32:annuity_pv" -> wrap(FiniteMath.annuityPv((float) a[0], (float) a[1], (float) a[2], when));
            case "f64:annuity_fv" -> wrap(FiniteMath.annuityFv(a[0], a[1], a[2], when));
            case "f32:annuity_fv" -> wrap(FiniteMath.annuityFv((float) a[0], (float) a[1], (float) a[2], when));
            case "f64:growing_annuity_pv" -> wrap(FiniteMath.growingAnnuityPv(a[0], a[1], a[2], a[3]));
            case "f32:growing_annuity_pv" -> wrap(FiniteMath.growingAnnuityPv((float) a[0], (float) a[1], (float) a[2], (float) a[3]));
            case "f64:perpetuity" -> wrap(FiniteMath.perpetuity(a[0], a[1], when));
            case "f32:perpetuity" -> wrap(FiniteMath.perpetuity((float) a[0], (float) a[1], when));
            case "f64:growing_perpetuity" -> wrap(FiniteMath.growingPerpetuity(a[0], a[1], a[2]));
            case "f32:growing_perpetuity" -> wrap(FiniteMath.growingPerpetuity((float) a[0], (float) a[1], (float) a[2]));
            case "f64:sinking_fund_payment" -> wrap(FiniteMath.sinkingFundPayment(a[0], a[1], a[2], when));
            case "f32:sinking_fund_payment" -> wrap(FiniteMath.sinkingFundPayment((float) a[0], (float) a[1], (float) a[2], when));
            case "f64:straight_line" -> wrap(FiniteMath.straightLine(a[0], a[1], (long) a[2]));
            case "f32:straight_line" -> wrap(FiniteMath.straightLine((float) a[0], (float) a[1], (long) a[2]));
            case "f64:declining_balance" -> wrap(FiniteMath.decliningBalance(a[0], a[1], (long) a[2], (long) a[3]));
            case "f32:declining_balance" -> wrap(FiniteMath.decliningBalance((float) a[0], (float) a[1], (long) a[2], (long) a[3]));
            case "f64:double_declining_balance" -> wrap(FiniteMath.doubleDecliningBalance(a[0], a[1], (long) a[2], (long) a[3]));
            case "f32:double_declining_balance" -> wrap(FiniteMath.doubleDecliningBalance((float) a[0], (float) a[1], (long) a[2], (long) a[3]));
            case "f64:sum_of_years_digits" -> wrap(FiniteMath.sumOfYearsDigits(a[0], a[1], (long) a[2], (long) a[3]));
            case "f32:sum_of_years_digits" -> wrap(FiniteMath.sumOfYearsDigits((float) a[0], (float) a[1], (long) a[2], (long) a[3]));
            case "f64:balance_after" -> wrap(FiniteMath.balanceAfter(a[0], (long) a[1], a[2], (long) a[3]));
            case "f32:balance_after" -> wrap(FiniteMath.balanceAfter((float) a[0], (long) a[1], (float) a[2], (long) a[3]));
            case "f64:total_interest" -> wrap(FiniteMath.totalInterest(a[0], (long) a[1], a[2]));
            case "f32:total_interest" -> wrap(FiniteMath.totalInterest((float) a[0], (long) a[1], (float) a[2]));
            case "f64:total_paid" -> wrap(FiniteMath.totalPaid(a[0], (long) a[1], a[2]));
            case "f32:total_paid" -> wrap(FiniteMath.totalPaid((float) a[0], (long) a[1], (float) a[2]));
            case "f64:npv" -> wrap(FiniteMath.npv(a[0], (sl(a, 1, a.length - 1))));
            case "f32:npv" -> wrap(FiniteMath.npv((float) a[0], fl(sl(a, 1, a.length - 1))));
            case "f64:irr" -> wrap(FiniteMath.irr((sl(a, 0, a.length))));
            case "f32:irr" -> wrap(FiniteMath.irr(fl(sl(a, 0, a.length))));
            case "f64:mirr" -> wrap(FiniteMath.mirr((sl(a, 2, a.length - 2)), a[0], a[1]));
            case "f32:mirr" -> wrap(FiniteMath.mirr(fl(sl(a, 2, a.length - 2)), (float) a[0], (float) a[1]));
            case "f64:add" -> wrap(FiniteMath.add((int) a[0], (int) a[1], (sl(a, 2, (int) a[0] * (int) a[1])), (sl(a, 2 + (int) a[0] * (int) a[1], (int) a[0] * (int) a[1]))));
            case "f32:add" -> wrap(FiniteMath.add((int) a[0], (int) a[1], fl(sl(a, 2, (int) a[0] * (int) a[1])), fl(sl(a, 2 + (int) a[0] * (int) a[1], (int) a[0] * (int) a[1]))));
            case "f64:multiply" -> wrap(FiniteMath.multiply((int) a[0], (int) a[1], (int) a[2], (sl(a, 3, (int) a[0] * (int) a[1])), (sl(a, 3 + (int) a[0] * (int) a[1], (int) a[1] * (int) a[2]))));
            case "f32:multiply" -> wrap(FiniteMath.multiply((int) a[0], (int) a[1], (int) a[2], fl(sl(a, 3, (int) a[0] * (int) a[1])), fl(sl(a, 3 + (int) a[0] * (int) a[1], (int) a[1] * (int) a[2]))));
            case "f64:power" -> wrap(FiniteMath.power((int) a[0], (sl(a, 2, (int) a[0] * (int) a[0])), (long) a[1]));
            case "f32:power" -> wrap(FiniteMath.power((int) a[0], fl(sl(a, 2, (int) a[0] * (int) a[0])), (long) a[1]));
            case "f64:determinant" -> wrap(FiniteMath.determinant((int) a[0], (sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f32:determinant" -> wrap(FiniteMath.determinant((int) a[0], fl(sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f64:solve" -> wrap(FiniteMath.solve((int) a[0], (sl(a, 1, (int) a[0] * (int) a[0])), (sl(a, 1 + (int) a[0] * (int) a[0], (int) a[0]))));
            case "f32:solve" -> wrap(FiniteMath.solve((int) a[0], fl(sl(a, 1, (int) a[0] * (int) a[0])), fl(sl(a, 1 + (int) a[0] * (int) a[0], (int) a[0]))));
            case "f64:inverse" -> wrap(FiniteMath.inverse((int) a[0], (sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f32:inverse" -> wrap(FiniteMath.inverse((int) a[0], fl(sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f64:is_row_stochastic" -> wrap(FiniteMath.isRowStochastic((int) a[0], (sl(a, 2, (int) a[0] * (int) a[0])), a[1]));
            case "f32:is_row_stochastic" -> wrap(FiniteMath.isRowStochastic((int) a[0], fl(sl(a, 2, (int) a[0] * (int) a[0])), (float) a[1]));
            case "f64:distribution_after" -> wrap(FiniteMath.distributionAfter((int) a[0], (sl(a, 2, (int) a[0] * (int) a[0])), (sl(a, 2 + (int) a[0] * (int) a[0], (int) a[0])), (long) a[1]));
            case "f32:distribution_after" -> wrap(FiniteMath.distributionAfter((int) a[0], fl(sl(a, 2, (int) a[0] * (int) a[0])), fl(sl(a, 2 + (int) a[0] * (int) a[0], (int) a[0])), (long) a[1]));
            case "f64:stationary_distribution" -> wrap(FiniteMath.stationaryDistribution((int) a[0], (sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f32:stationary_distribution" -> wrap(FiniteMath.stationaryDistribution((int) a[0], fl(sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f64:fundamental_matrix" -> wrap(FiniteMath.fundamentalMatrix((int) a[0], (sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f32:fundamental_matrix" -> wrap(FiniteMath.fundamentalMatrix((int) a[0], fl(sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f64:expected_steps" -> wrap(FiniteMath.expectedSteps((int) a[0], (sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f32:expected_steps" -> wrap(FiniteMath.expectedSteps((int) a[0], fl(sl(a, 1, (int) a[0] * (int) a[0]))));
            case "f64:absorption_probabilities" -> wrap(FiniteMath.absorptionProbabilities((int) a[0], (int) a[1], (sl(a, 2, (int) a[0] * (int) a[0])), (sl(a, 2 + (int) a[0] * (int) a[0], (int) a[0] * (int) a[1]))));
            case "f32:absorption_probabilities" -> wrap(FiniteMath.absorptionProbabilities((int) a[0], (int) a[1], fl(sl(a, 2, (int) a[0] * (int) a[0])), fl(sl(a, 2 + (int) a[0] * (int) a[0], (int) a[0] * (int) a[1]))));
            case "f64:schedule" -> wrap(rec(FiniteMath.schedule(a[0], (long) a[1], a[2]), (int) a[3]));
            case "f32:schedule" -> wrap(rec(FiniteMath.schedule((float) a[0], (long) a[1], (float) a[2]), (int) a[3]));
            default -> throw new IllegalStateException("no replay for " + key);
        };
    }

    private static String normal(String s) {
        return s.replace("_", "").toLowerCase(Locale.ROOT);
    }

    private static void replay(String file, boolean f32) throws IOException {
        double eps = f32 ? 0x1p-23 : 0x1p-52;
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/" + file))) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) {
                continue;
            }
            String[] f = line.split("\t", -1);
            String name = f[0];
            String key = (f32 ? "f32:" : "f64:") + name;
            When when = f[2].equals("begin") ? When.BEGIN : When.END;
            double[] a = list(f[3]);
            String id = file + " " + name + " case " + f[1];
            SEEN.add(key);
            rows++;
            if (f[4].startsWith("err:")) {
                String kind = f[4].split(":")[1];
                try {
                    dispatch(key, a, when);
                    FAILURES.add(id + ": expected error " + kind + ", got a value");
                } catch (FiniteMathException e) {
                    String[] tag = f[4].split(":");
                    if (!normal(e.kind().name()).equals(normal(kind))) {
                        FAILURES.add(id + ": expected error " + kind + ", got " + e.kind());
                    } else if (tag.length > 2 && !e.field().isEmpty() && !normal(e.field()).equals(normal(tag[2]))) {
                        FAILURES.add(id + ": expected input " + tag[2] + ", got " + e.field());
                    }
                }
                continue;
            }
            double[] o = list(f[4]);
            double[] scale = list(f[5]);
            double k = number(f[6]);
            double[] y;
            try {
                y = dispatch(key, a, when);
            } catch (FiniteMathException e) {
                FAILURES.add(id + ": unexpected " + e.getMessage());
                continue;
            }
            if (y.length != o.length) {
                FAILURES.add(id + ": length " + y.length + " differs from " + o.length);
                continue;
            }
            for (int i = 0; i < o.length; i++) {
                double s = scale.length == 1 ? scale[0] : scale[i];
                double err = Math.abs(y[i] - o[i]);
                if (!(err <= k * eps * s)) {
                    FAILURES.add(id + " element " + i + ": got " + y[i] + ", fixture " + o[i] + ", tolerance "
                            + k * eps * s);
                }
            }
        }
        System.out.println(file + ": " + rows + " rows replayed");
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws IOException when a fixture file cannot be read
     */
    public static void main(String[] args) throws IOException {
        replay("finite.tsv", false);
        replay("finite_f32.tsv", true);
        if (SEEN.size() < 80) {
            FAILURES.add("only " + SEEN.size() + " function forms were replayed");
        }
        if (!FAILURES.isEmpty()) {
            FAILURES.stream().limit(30).forEach(System.out::println);
            System.out.println(FAILURES.size() + " replay failures");
            System.exit(1);
        }
        System.out.println("ReplayTest ok");
    }
}
