package com.ricemath.finitemath;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Replays tests/fixtures/bonds.tsv and daycount.tsv through the Java methods and tests invalid input. */
public final class BondsTest {
    private static final double EPS = Math.ulp(1.0);
    private static final List<String> FAILURES = new ArrayList<>();

    private BondsTest() {
    }

    private static void expect(boolean ok, String what) {
        if (!ok) {
            FAILURES.add(what);
        }
    }

    private static List<String[]> rows(String file, String kind) throws IOException {
        List<String[]> out = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/" + file))) {
            if (line.startsWith(kind + "\t")) {
                String[] all = line.split("\t");
                String[] rest = new String[all.length - 1];
                System.arraycopy(all, 1, rest, 0, rest.length);
                out.add(rest);
            }
        }
        return out;
    }

    private static double n(String s) {
        return Double.parseDouble(s);
    }

    private static double rel(double y, double o) {
        return Math.abs(y - o) / Math.max(Math.abs(o), 1e-300);
    }

    private static int[] date(String[] r, int i) {
        return new int[] {Integer.parseInt(r[i]), Integer.parseInt(r[i + 1]), Integer.parseInt(r[i + 2])};
    }

    private static long[] fraction(String text) {
        String[] p = text.split("/");
        return new long[] {Long.parseLong(p[0]), p.length > 1 ? Long.parseLong(p[1]) : 1};
    }

    private static boolean rejected(Runnable call) {
        try {
            call.run();
        } catch (FiniteMathException e) {
            return e.kind() == ErrorKind.INVALID_INPUT;
        }
        return false;
    }

    /**
     * Runs the replay from the repository root.
     *
     * @param args not used
     * @throws IOException when a reference file cannot be read
     */
    public static void main(String[] args) throws IOException {
        List<String[]> prices = rows("bonds.tsv", "price");
        expect(prices.size() > 150, "price rows");
        for (String[] r : prices) {
            long f = Long.parseLong(r[2]);
            long p = Long.parseLong(r[3]);
            String row = String.join(" ", r);
            Bonds.Price price = FiniteMath.bondPrice(n(r[0]), n(r[1]), f, p, n(r[4]), n(r[5]), n(r[6]));
            expect(rel(price.dirty(), n(r[7])) <= 16 * EPS && rel(price.accrued(), n(r[8])) <= 16 * EPS
                    && rel(price.clean(), n(r[9])) <= 16 * EPS, "price " + row);
            Bonds.Duration d = FiniteMath.bondDuration(n(r[0]), n(r[1]), f, p, n(r[4]), n(r[5]), n(r[6]));
            expect(rel(d.macaulay(), n(r[10])) <= 256 * EPS && rel(d.modified(), n(r[11])) <= 256 * EPS
                    && rel(d.convexity(), n(r[12])) <= 256 * EPS && rel(d.priceChange1Bp(), n(r[13])) <= 256 * EPS,
                    "duration " + row);
        }
        for (String[] r : rows("bonds.tsv", "yield")) {
            long f = Long.parseLong(r[2]);
            long p = Long.parseLong(r[3]);
            double y = FiniteMath.bondYield(n(r[6]), n(r[0]), n(r[1]), f, p, n(r[4]), n(r[5]));
            double scale = Math.abs(n(r[7])) + 1.0 / FiniteMath.bondDuration(n(r[0]), n(r[1]), f, p, n(r[4]), n(r[5]), n(r[7])).modified();
            expect(Math.abs(y - n(r[7])) <= 16 * EPS * scale, "yield " + String.join(" ", r));
        }
        List<String[]> zeros = rows("bonds.tsv", "zero");
        expect(zeros.size() > 20, "zero rows");
        for (String[] r : zeros) {
            long f = Long.parseLong(r[1]);
            expect(rel(FiniteMath.zeroCouponPrice(n(r[0]), n(r[3]), f, n(r[2])), n(r[4])) <= 16 * EPS, "zero price " + String.join(" ", r));
            double y = FiniteMath.zeroCouponYield(n(r[4]), n(r[0]), f, n(r[2]));
            expect(Math.abs(y - n(r[5])) <= 16 * EPS * (Math.abs(n(r[5])) + 1.0 / n(r[2])), "zero yield " + String.join(" ", r));
        }
        List<String[]> pairs = rows("daycount.tsv", "pair");
        expect(pairs.size() == 2000, "pair rows");
        for (String[] r : pairs) {
            int[] a = date(r, 0);
            int[] b = date(r, 3);
            expect(FiniteMath.daysBetween(a, b) == Long.parseLong(r[6]), "days " + String.join(" ", r));
            Bonds.Convention[] all = Bonds.Convention.values();
            for (int c = 0; c < 6; c++) {
                Bonds.DayCount f = FiniteMath.dayCountFactor(a, b, all[c], null, 0);
                long[] w = fraction(r[7 + c]);
                expect(f.numerator() * w[1] == w[0] * f.denominator(), "fraction " + c + " " + String.join(" ", r));
                double exact = (double) w[0] / w[1];
                expect(Math.abs(f.factor() - exact) <= 4 * EPS * Math.abs(exact), "factor " + c);
            }
        }
        List<String[]> icma = rows("daycount.tsv", "icma");
        expect(icma.size() == 300, "icma rows");
        for (String[] r : icma) {
            Bonds.DayCount f = FiniteMath.dayCountFactor(date(r, 0), date(r, 3), Bonds.Convention.ACTUAL_ACTUAL_ICMA, date(r, 6), Long.parseLong(r[9]));
            long[] w = fraction(r[10]);
            expect(f.numerator() * w[1] == w[0] * f.denominator(), "icma " + String.join(" ", r));
        }
        expect(rejected(() -> FiniteMath.bondPrice(100, 0.05, 0, 10, 100, 1, 0.04)), "zero frequency");
        expect(rejected(() -> FiniteMath.daysBetween(new int[] {2023, 2, 30}, new int[] {2023, 3, 1})), "bad date");
        expect(FiniteMath.isLeapYear(2024) && !FiniteMath.isLeapYear(1900), "leap years");
        expect(Math.abs(FiniteMath.bondPrice(100f, 0.05f, 1, 1, 100f, 1f, 0f).dirty() - 105f) < 1e-3f, "f32 price");
        if (!FAILURES.isEmpty()) {
            FAILURES.stream().limit(20).forEach(System.out::println);
            throw new AssertionError(FAILURES.size() + " failures");
        }
        System.out.println("BondsTest ok");
    }
}
