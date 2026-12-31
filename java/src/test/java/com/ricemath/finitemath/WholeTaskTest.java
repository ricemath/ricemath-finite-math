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

    private static void rejected(Runnable call, String field) {
        try {
            call.run();
        } catch (FiniteMathException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "invalid input kind for " + field);
            check(e.field().equals(field), "field " + e.field() + " != " + field);
            return;
        }
        throw new AssertionError("accepted " + field);
    }

    private static void nullRejected(Runnable call) {
        try {
            call.run();
        } catch (NullPointerException e) {
            return;
        }
        throw new AssertionError("accepted null");
    }

    private static void boundaries() {
        LocalDate first = LocalDate.of(2027, 1, 31);
        check(FiniteMath.loanSummary(1200, 0, 12, 2, first).lastDate()
                .equals(LocalDate.of(2027, 2, 28)), "month end");
        check(FiniteMath.loanSummary(1200, 0, 12, 2, LocalDate.of(2028, 1, 31)).lastDate()
                .equals(LocalDate.of(2028, 2, 29)), "leap month end");
        check(FiniteMath.loanSummary(1200, 0, 52, 3, first).lastDate()
                .equals(first.plusDays(14)), "weekly date");
        check(FiniteMath.loanSummary(1200, 0, 26, 3, first).lastDate()
                .equals(first.plusDays(28)), "fortnightly date");
        WholeTask.LoanTerms a = new WholeTask.LoanTerms(1200, 0, 12, 12, 0);
        WholeTask.LoanTerms b = new WholeTask.LoanTerms(1200, 0, 12, 12, 10);
        check(FiniteMath.loanCompare(a, b).cheaper() == WholeTask.Cheaper.FIRST, "first cheaper");
        check(FiniteMath.loanCompare(b, a).cheaper() == WholeTask.Cheaper.SECOND, "second cheaper");
        check(FiniteMath.loanCompare(a, a).cheaper() == WholeTask.Cheaper.EQUAL, "equal loans");
        WholeTask.ExtraPaymentEffect unchanged = FiniteMath.extraPaymentEffect(1200, 0, 12, 12, 0);
        check(unchanged.paymentsSaved() == 0 && unchanged.interestSaved() == 0, "no extra payment");
        check(FiniteMath.extraPaymentEffect(1200, 0, 12, 12, 2000).paymentsAfter() == 1, "one payment");
        check(FiniteMath.savingsGoal(100, 200, 0, 12, 12, When.END).reachedWithoutDeposits(),
                "goal already reached");
        rejected(() -> FiniteMath.loanSummary(Double.NaN, 0, 12, 12, first), "principal");
        rejected(() -> FiniteMath.loanSummary(1200, 0, 5, 12, first), "payments_per_year");
        rejected(() -> FiniteMath.loanSummary(1200, 0, 12, -1, first), "payments");
        rejected(() -> FiniteMath.loanSummary(1200, 0, 0x1_0000_0000L, 12, first), "payments_per_year");
        rejected(() -> FiniteMath.loanSummary(1200, 0, 12, 12, LocalDate.of(10000, 1, 1)), "first_date");
        rejected(() -> FiniteMath.loanCompare(a, new WholeTask.LoanTerms(1200, 0, 12, 12, -1)), "fees");
        rejected(() -> FiniteMath.extraPaymentEffect(1200, 0, 12, 12, -1), "extra_payment");
        rejected(() -> FiniteMath.savingsGoal(100, -1, 0, 12, 12, When.END), "start_balance");
        rejected(() -> FiniteMath.savingsGoal(100, 0, 0, 12, 0, When.END), "deposits");
        nullRejected(() -> FiniteMath.loanSummary(1200, 0, 12, 12, null));
        nullRejected(() -> FiniteMath.loanCompare(null, a));
        nullRejected(() -> FiniteMath.loanCompare(a, null));
        nullRejected(() -> FiniteMath.savingsGoal(100, 0, 0, 12, 12, null));
        // Given invalid calls, the next valid call still succeeds without stored error state.
        check(FiniteMath.loanSummary(1200, 0, 12, 12, first).payment() > 0, "recovery");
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
                    WholeTask.Cheaper expected = d(r, 12) < d(r, 13) ? WholeTask.Cheaper.FIRST
                            : d(r, 12) > d(r, 13) ? WholeTask.Cheaper.SECOND : WholeTask.Cheaper.EQUAL;
                    check(c.cheaper() == expected, "cheaper loan");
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
        for (int code = 0; code <= 8; code++) {
            check(FiniteMath.errorKindName(code | 0x100).equals(FiniteMath.statusName(code)),
                    "encoded error kind " + code);
        }
        check(FiniteMath.errorKindName(99).equals("unknown"), "unknown kind");
        check(FiniteMath.statusName(-1).equals("unknown"), "unknown status");
        boundaries();
        System.out.println("WholeTaskTest ok");
    }
}
