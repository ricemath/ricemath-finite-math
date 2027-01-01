package com.ricemath.finitemath;

import java.io.IOException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;

/** Checks that plain double and float calls keep their signatures, bits and errors, and that the README order holds. */
public final class CompatibilityTest {
    private CompatibilityTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAILED: " + what);
            System.exit(1);
        }
    }

    private static long bits(double x) {
        return Double.doubleToRawLongBits(x);
    }

    private static boolean plain(Class<?> t) {
        return t == double.class || t == float.class || t == long.class || t == double[].class
                || t == float[].class || t == When.class;
    }

    /** Checks exact signatures of the record APIs, which the C header exposes only in double precision. */
    private static void wholeTaskSignature(Method method) {
        Class<?>[] parameters = switch (method.getName()) {
            case "loanSummary" -> new Class<?>[] {double.class, double.class, long.class, long.class,
                java.time.LocalDate.class};
            case "loanCompare" -> new Class<?>[] {WholeTask.LoanTerms.class, WholeTask.LoanTerms.class};
            case "extraPaymentEffect" -> new Class<?>[] {double.class, double.class, long.class, long.class,
                double.class};
            case "savingsGoal" -> new Class<?>[] {double.class, double.class, double.class, long.class,
                long.class, When.class};
            default -> throw new AssertionError("unexpected record API " + method);
        };
        Class<?> result = switch (method.getName()) {
            case "loanSummary" -> WholeTask.LoanSummary.class;
            case "loanCompare" -> WholeTask.LoanComparison.class;
            case "extraPaymentEffect" -> WholeTask.ExtraPaymentEffect.class;
            case "savingsGoal" -> WholeTask.SavingsGoal.class;
            default -> throw new AssertionError(method);
        };
        check(Arrays.equals(method.getParameterTypes(), parameters) && method.getReturnType() == result,
                "whole task signature " + method);
    }

    /** Every plain method has matching double and float forms, or an exact C record signature. */
    private static void signatures() {
        Set<String> doubles = new HashSet<>();
        Set<String> floats = new HashSet<>();
        for (Method m : FiniteMath.class.getDeclaredMethods()) {
            if (!Modifier.isPublic(m.getModifiers()) || !Modifier.isStatic(m.getModifiers())) {
                continue;
            }
            if (m.getName().endsWith("Propagate") || m.getParameterCount() == 0) {
                continue;
            }
            if (Set.of("loanSummary", "loanCompare", "extraPaymentEffect", "savingsGoal").contains(m.getName())) {
                wholeTaskSignature(m);
                continue;
            }
            boolean allPlain = Arrays.stream(m.getParameterTypes()).allMatch(CompatibilityTest::plain);
            if (!allPlain) {
                continue;
            }
            Class<?>[] p = m.getParameterTypes();
            boolean hasFloat = Arrays.asList(p).contains(float.class) || Arrays.asList(p).contains(float[].class);
            Class<?> r = m.getReturnType();
            String key = m.getName() + "/" + p.length;
            if (hasFloat) {
                floats.add(key);
                check(r == float.class || r == float[].class || r == PeriodF32.class || r == PeriodF32[].class
                        || r.getSimpleName().endsWith("F32") || r == boolean.class || r == long.class, "float return type of " + m);
            } else {
                doubles.add(key);
                check(r != float.class && r != float[].class && r != PeriodF32.class && r != PeriodF32[].class
                        && !r.getSimpleName().endsWith("F32"),
                        "double return type of " + m);
            }
        }
        check(doubles.size() >= 30, "plain double forms found: " + doubles.size());
        for (String k : doubles) {
            check(floats.contains(k), "float form of " + k);
        }
    }

    /** Plain calls compile without a cast, give the types of the plain API and equal the exact measured value. */
    private static void bitsAndTypes() {
        double d = FiniteMath.pmt(0.005, 360.0, 200000.0, 0.0, When.END);
        float f = FiniteMath.pmt(0.005f, 360.0f, 200000.0f, 0.0f, When.END);
        UncertainResult u = FiniteMath.pmt(Measured.exact(0.005), Measured.exact(360.0), Measured.exact(200000.0),
                Measured.exact(0.0), When.END);
        check(bits(d) == bits(u.value()), "plain pmt equals exact measured pmt");
        check(u.stdDev() == 0.0, "exact inputs give std dev 0");
        check(Float.floatToRawIntBits(f) == Float.floatToRawIntBits(
                FiniteMath.pmt(0.005f, 360.0f, 200000.0f, 0.0f, When.END)), "float repeatable");
        check(Math.abs(f - d) <= 1e-3 * Math.abs(d), "float near double");
        double s = FiniteMath.simpleInterest(1000.0, 0.05, 2.0);
        float sf = FiniteMath.simpleInterest(1000.0f, 0.05f, 2.0f);
        check(Math.abs(s - 100.0) < 1e-9 && Math.abs(sf - 100.0f) < 1e-3f, "simple interest values");
        double n = FiniteMath.npv(0.1, new double[] {-100.0, 60.0, 60.0});
        float nf = FiniteMath.npv(0.1f, new float[] {-100.0f, 60.0f, 60.0f});
        check(Math.abs(n - nf) < 1e-3, "npv double and float");
    }

    /** A plain call with a bad input throws the same error as before, with no uncertainty text. */
    private static void errors() {
        try {
            FiniteMath.pmt(-1.0, 360.0, 200000.0, 0.0, When.END);
            check(false, "no exception");
        } catch (FiniteMathException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "plain error kind");
            check(e.field().equals("rate"), "plain error field");
            check(e.reason().equals("must be finite and greater than -1"), "plain error reason: " + e.reason());
            check(!e.getMessage().contains("std_dev"), "no uncertainty text in a plain error");
        }
        try {
            FiniteMath.pmt(Double.NaN, 360.0, 200000.0, 0.0, When.END);
            check(false, "no exception for NaN");
        } catch (FiniteMathException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("rate"), "plain NaN error");
        }
        try {
            FiniteMath.pmt(Measured.exact(-1.0), Measured.exact(360.0), Measured.exact(200000.0),
                    Measured.exact(0.0), When.END);
            check(false, "no exception for measured");
        } catch (FiniteMathException e) {
            check(e.field().equals("rate"), "measured error names the input");
        }
    }

    private static String readme() {
        try {
            return Files.readString(Path.of("java/README.md"));
        } catch (IOException e) {
            throw new IllegalStateException("cannot read java/README.md", e);
        }
    }

    /** The plain example comes first and the measured section comes later. */
    private static void readmeOrder() {
        String text = readme();
        int example = text.indexOf("## A complete example");
        int unchanged = text.indexOf("Plain calls do not change");
        int measured = text.indexOf("## Measured inputs and uncertainty");
        check(example > 0 && unchanged > example && measured > unchanged, "README section order");
        String intro = text.substring(0, measured);
        int start = intro.indexOf("## A complete example");
        int end = intro.indexOf("## How to read an error");
        String firstExample = intro.substring(start, end);
        check(!firstExample.toLowerCase().contains("uncertain") && !firstExample.contains("Measured"),
                "intro example has no uncertainty text");
        String tail = text.substring(measured);
        check(tail.contains("FiniteMath.pmt(0.06 / 12, 360, 200000.0, 0.0, When.END)")
                && tail.contains("new Measured(") && tail.contains("near_limit")
                && tail.contains("standard deviation") && tail.contains("unavailable"), "measured section content");
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        signatures();
        bitsAndTypes();
        errors();
        readmeOrder();
        System.out.println("CompatibilityTest ok");
    }
}
