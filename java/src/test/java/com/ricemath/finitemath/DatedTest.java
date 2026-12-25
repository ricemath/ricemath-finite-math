package com.ricemath.finitemath;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.LocalDate;
import java.util.List;
import java.util.Locale;

/** Replays the xnpv and xirr rows of tests/fixtures/dated.tsv with the tolerance of tests/dated.rs. */
public final class DatedTest {
    private static final double EPS = 2.220446049250313e-16;

    private DatedTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAILED: " + what);
            System.exit(1);
        }
    }

    /**
     * Runs the checks from the repository root.
     *
     * @param args not used
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        double worstX = 0;
        double worstI = 0;
        int nx = 0;
        int ni = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/dated.tsv"))) {
            String[] f = line.split("\t");
            if (line.startsWith("#") || !(f[0].equals("xnpv") || f[0].equals("xirr"))) {
                continue;
            }
            double[] v = new double[f.length - 1];
            for (int i = 1; i < f.length; i++) {
                v[i - 1] = Double.parseDouble(f[i]);
            }
            if (f[0].equals("xnpv")) {
                int k = (int) v[1];
                double[] a = java.util.Arrays.copyOfRange(v, 2, 2 + k);
                long[] d = new long[k];
                double[] years = new double[k];
                LocalDate[] dates = new LocalDate[k];
                for (int i = 0; i < k; i++) {
                    d[i] = (long) v[2 + k + i];
                    years[i] = d[i] / 365.0;
                    dates[i] = LocalDate.ofEpochDay(d[i]);
                }
                double y = FiniteMath.xnpv(v[0], a, d);
                check(FiniteMath.xnpv(v[0], a, dates) == y, "LocalDate form equals day numbers");
                double z = FiniteMath.npvDated(v[0], a, years);
                double want = v[2 + 2 * k];
                double scale = v[2 + 2 * k + 1];
                worstX = Math.max(worstX, Math.abs(y - want) / (scale * EPS));
                worstX = Math.max(worstX, Math.abs(z - want) / (scale * EPS));
                nx++;
            } else {
                int k = (int) v[0];
                double[] a = java.util.Arrays.copyOfRange(v, 1, 1 + k);
                long[] d = new long[k];
                for (int i = 0; i < k; i++) {
                    d[i] = (long) v[1 + k + i];
                }
                double[] o = java.util.Arrays.copyOfRange(v, 1 + 2 * k, v.length);
                double r = FiniteMath.xirr(a, d, 0.1);
                double x = 1 + o[0];
                double allowed = Math.max(EPS * o[1] / Math.abs(o[2]) * x, EPS * x);
                worstI = Math.max(worstI, Math.abs(r - o[0]) / allowed);
                ni++;
            }
        }
        check(nx >= 21 && ni >= 18 && worstX <= 64 && worstI <= 64,
                "replay: xnpv " + nx + " worst " + worstX + ", xirr " + ni + " worst " + worstI);

        double[] two = {-100.0, 110.0};
        FiniteMathException e = null;
        try {
            FiniteMath.xnpv(0.1, two, new long[] {10, 5});
        } catch (FiniteMathException ex) {
            e = ex;
        }
        check(e != null && e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("day_numbers"), "day before first");
        double[] roots = FiniteMath.xirrAll(two, new long[] {0, 365}, -0.5, 5.0);
        check(roots.length == 1 && Math.abs(roots[0] - 0.1) < 1e-9, "xirrAll");
        Measured u = FiniteMath.xirrU(two, new double[] {1.0, 1.0}, new long[] {0, 365}, 0.1);
        check(Math.abs(u.value() - 0.1) < 1e-9 && u.stdDev() > 0, "xirrU");
        Measured w = FiniteMath.xnpvU(0.1, 0.0, two, new double[] {1.0, 1.0}, new long[] {0, 365});
        check(Math.abs(w.value()) < 1e-9 && w.stdDev() > 0, "xnpvU");
        check(Math.abs(FiniteMath.xnpv(0.1f, new float[] {-100f, 110f}, new long[] {0, 365})) < 1e-3, "xnpv f32");
        check(Math.abs(FiniteMath.xnpvWith(0.1, two, new long[] {0, 360}, 360.0)) < 1e-9, "xnpvWith");
        check(Math.abs(FiniteMath.irrDated(two, new double[] {0.0, 1.0}) - 0.1) < 1e-9, "irrDated");

        double[] amounts = {-10000, 2750, 4250, 3250, 2750};
        long[] days = {0, 60, 303, 411, 456};
        String page = Files.readString(Path.of("java/README.md"));
        for (String shown : List.of(
                String.format(Locale.ROOT, "dated xnpv %.6f", FiniteMath.xnpv(0.09, amounts, days)),
                String.format(Locale.ROOT, "dated xirr %.6f", FiniteMath.xirr(amounts, days, 0.1)))) {
            check(page.contains(shown), "java/README.md does not show: " + shown);
        }
        System.out.println("DatedTest ok");
    }
}
