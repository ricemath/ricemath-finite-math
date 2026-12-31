package com.ricemath.finitemath;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.LocalDate;

/** Replays the generated whole-task references through the Java C bindings. */
public final class WholeTaskTest {
    private WholeTaskTest() {
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static void close(double actual, double expected, double tolerance) {
        check(Math.abs(actual - expected) <= tolerance * Math.max(1.0, Math.abs(expected)),
                actual + " != " + expected);
    }

    private static double d(String[] row, int i) {
        return Double.parseDouble(row[i + 1]);
    }

    private static long u(String[] row, int i) {
        return Long.parseLong(row[i + 1]);
    }

    private static WholeTask.LoanTerms terms(String[] row, int i) {
        return new WholeTask.LoanTerms(d(row, i), d(row, i + 1), u(row, i + 2),
                u(row, i + 3), d(row, i + 4));
    }

    /**
     * Given generated references, when Java calls the C functions, then all result fields agree.
     *
     * @param args not used
     * @throws IOException when the generated references cannot be read
     */
    public static void main(String[] args) throws IOException {
        int[] counts = new int[4];
        for (String line : Files.readAllLines(Path.of("tests/fixtures/whole_task.tsv"))) {
            String[] r = line.split("\t");
            switch (r[0]) {
                case "loan_summary" -> {
                    counts[0]++;
                    WholeTask.LoanSummary s = FiniteMath.loanSummary(d(r, 0), d(r, 1), u(r, 2),
                            u(r, 3), LocalDate.of(2027, 1, 1));
                    close(s.payment(), d(r, 4), 1e-12);
                    close(s.totalPaid(), d(r, 5), 1e-12);
                    close(s.totalInterest(), d(r, 6), 1e-9);
                    close(s.firstInterest(), d(r, 7), 1e-12);
                    close(s.firstPrincipal(), d(r, 8), 1e-12);
                    check(!s.lastDate().isBefore(LocalDate.of(2027, 1, 1)), "last date");
                }
                case "loan_compare" -> {
                    counts[1]++;
                    WholeTask.LoanComparison c = FiniteMath.loanCompare(terms(r, 0), terms(r, 5));
                    close(c.paymentA(), d(r, 10), 1e-12);
                    close(c.paymentB(), d(r, 11), 1e-12);
                    close(c.totalCostA(), d(r, 12), 1e-12);
                    close(c.totalCostB(), d(r, 13), 1e-12);
                    close(c.paymentDifference(), c.paymentB() - c.paymentA(), 1e-12);
                    close(c.costDifference(), c.totalCostB() - c.totalCostA(), 1e-12);
                }
                case "extra_payment_effect" -> {
                    counts[2]++;
                    WholeTask.ExtraPaymentEffect e = FiniteMath.extraPaymentEffect(d(r, 0), d(r, 1),
                            u(r, 2), u(r, 3), d(r, 4));
                    check(e.paymentsAfter() == u(r, 5), "payments after");
                    check(e.paymentsBefore() == u(r, 3), "payments before");
                    check(e.paymentsSaved() == e.paymentsBefore() - e.paymentsAfter(), "payments saved");
                    close(e.interestSaved(), d(r, 6), 1e-8);
                    close(e.lastPaymentAmount(), d(r, 7), 1e-7);
                    close(e.interestBefore() - e.interestAfter(), e.interestSaved(), 1e-8);
                    close(e.payment(), FiniteMath.loanSummary(d(r, 0), d(r, 1), u(r, 2), u(r, 3),
                            LocalDate.of(2027, 1, 1)).payment(), 1e-12);
                }
                case "savings_goal" -> {
                    counts[3]++;
                    WholeTask.SavingsGoal g = FiniteMath.savingsGoal(d(r, 0), d(r, 1), d(r, 2),
                            u(r, 3), u(r, 4), u(r, 5) == 0 ? When.END : When.BEGIN);
                    close(g.deposit(), d(r, 6), 1e-12);
                    close(g.totalDeposits(), d(r, 7), 1e-12);
                    close(g.interestEarned(), d(r, 8), 1e-9);
                    close(g.valueOfStart(), d(r, 9), 1e-12);
                    check(g.reachedWithoutDeposits() == (u(r, 10) == 1), "reached flag");
                }
                default -> { }
            }
        }
        for (int count : counts) {
            check(count > 0, "missing fixture category");
        }
        check(FiniteMath.errorKindName(1).equals("invalid_input"), "error kind name");
        check(FiniteMath.statusName(257).equals("unknown") && FiniteMath.errorKindName(257).equals("invalid_input"), "status name");
        check(FiniteMath.statusName(0).equals("ok"), "success name");
        System.out.println("WholeTaskTest ok");
    }
}
