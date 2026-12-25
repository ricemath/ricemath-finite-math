package com.ricemath.finitemath;

import com.ricemath.finitemath.LinearProgramming.ExactResult;
import com.ricemath.finitemath.LinearProgramming.Fraction;
import com.ricemath.finitemath.LinearProgramming.Relation;
import com.ricemath.finitemath.LinearProgramming.Result;
import com.ricemath.finitemath.LinearProgramming.Sense;
import com.ricemath.finitemath.LinearProgramming.Status;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Replays tests/data/simplex_cases.tsv through the Java linear programming calls. */
public final class LinearProgrammingTest {
    private LinearProgrammingTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAILED: " + what);
            System.exit(1);
        }
    }

    private static Fraction fr(String s) {
        String[] p = s.split("/");
        return p.length == 2 ? new Fraction(Long.parseLong(p[0]), Long.parseLong(p[1])) : Fraction.of(Long.parseLong(p[0]));
    }

    private static Fraction[] list(String s) {
        List<Fraction> r = new ArrayList<>();
        for (String t : s.trim().split("\\s+")) {
            if (!t.isEmpty()) {
                r.add(fr(t));
            }
        }
        return r.toArray(new Fraction[0]);
    }

    private static double[] doubles(Fraction[] v) {
        double[] d = new double[v.length];
        for (int i = 0; i < d.length; i++) {
            d[i] = v[i].toDouble();
        }
        return d;
    }

    private static Relation[] relations(String s) {
        String[] t = s.trim().split("\\s+");
        Relation[] r = new Relation[t.length];
        for (int i = 0; i < t.length; i++) {
            r[i] = t[i].equals("<=") ? Relation.LE : t[i].equals("=") ? Relation.EQ : Relation.GE;
        }
        return r;
    }

    private static boolean binary(Fraction[]... lists) {
        for (Fraction[] l : lists) {
            for (Fraction f : l) {
                if ((f.den() & (f.den() - 1)) != 0) {
                    return false;
                }
            }
        }
        return true;
    }

    /**
     * Runs the checks. The first argument is the path of the reference file.
     *
     * @param args the reference file path
     * @throws IOException when the file cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path file = Path.of(args.length > 0 ? args[0] : "tests/data/simplex_cases.tsv");
        int count = 0;
        for (String line : Files.readAllLines(file)) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            String[] f = line.split("\t");
            Sense sense = f[1].equals("max") ? Sense.MAXIMIZE : Sense.MINIMIZE;
            Fraction[] c = list(f[4]);
            Fraction[] a = list(f[5]);
            Relation[] rel = relations(f[6]);
            Fraction[] b = list(f[7]);
            ExactResult e = LinearProgramming.solveExact(sense, c, a, rel, b);
            boolean opt = f[0].equals("opt");
            check(opt ? e.status() == Status.OPTIMAL : e.status().name().equalsIgnoreCase(f[0]), "status " + f[0] + " " + e.status());
            if (opt) {
                check(e.objective().equals(fr(f[8])) || e.objective().toDouble() == fr(f[8]).toDouble(), "objective " + f[8]);
            }
            count++;
            if (!binary(c, a, b)) {
                continue;
            }
            Result d = LinearProgramming.solve(sense, doubles(c), doubles(a), rel, doubles(b));
            check(d.status() == e.status(), "double status");
            if (opt) {
                double want = fr(f[8]).toDouble();
                check(Math.abs(d.objective() - want) <= 1e-9 + 1e-9 * Math.abs(want), "double objective " + d.objective());
            }
        }
        check(count >= 120, "cases " + count);

        Fraction[] c = {Fraction.of(3), Fraction.of(5)};
        Fraction[] a = {Fraction.of(1), Fraction.of(0), Fraction.of(0), Fraction.of(2), Fraction.of(3), Fraction.of(2)};
        Relation[] rel = {Relation.LE, Relation.LE, Relation.LE};
        Fraction[] b = {Fraction.of(4), Fraction.of(12), Fraction.of(18)};
        int[] seen = {0};
        Status s = LinearProgramming.solveSteps(Sense.MAXIMIZE, c, a, rel, b, step -> {
            seen[0]++;
            return false;
        });
        check(s == Status.OPTIMAL && seen[0] >= 2, "steps " + seen[0]);

        try {
            LinearProgramming.solveSteps(Sense.MAXIMIZE, c, a, rel, b, step -> {
                throw new IllegalStateException("boom");
            });
            check(false, "callback error lost");
        } catch (IllegalStateException e) {
            check(e.getMessage().equals("boom"), "callback error text");
        }

        try {
            LinearProgramming.solve(Sense.MAXIMIZE, new double[] {1, 2}, new double[] {1}, rel, new double[] {1, 2, 3});
            check(false, "no exception for a wrong length");
        } catch (FiniteMathException e) {
            check(e.kind() == ErrorKind.LENGTH_MISMATCH, "length kind");
        }
        System.out.println("java linear programming: " + count + " cases ok");
    }
}
