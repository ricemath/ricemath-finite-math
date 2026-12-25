package com.ricemath.finitemath;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.util.function.Predicate;

/** Exact linear programming by the simplex method. Calls rm_finite_lp_solve, rm_finite_lp_solve_exact and rm_finite_lp_solve_steps. */
@SuppressWarnings("restricted")
public final class LinearProgramming {
    private static final int MAX = 64;

    private LinearProgramming() {
    }

    /** Maximize or minimize. */
    public enum Sense {
        /** Maximize. */
        MAXIMIZE(0),
        /** Minimize. */
        MINIMIZE(1);

        final int code;

        Sense(int code) {
            this.code = code;
        }
    }

    /** A row relation. */
    public enum Relation {
        /** Row is at most the right side. */
        LE(-1),
        /** Row equals the right side. */
        EQ(0),
        /** Row is at least the right side. */
        GE(1);

        final int code;

        Relation(int code) {
            this.code = code;
        }
    }

    /** End state of a solve. */
    public enum Status {
        /** An optimum was found. */
        OPTIMAL,
        /** No point fits every row. */
        INFEASIBLE,
        /** The objective has no bound. */
        UNBOUNDED
    }

    /**
     * An exact fraction with 64-bit parts.
     *
     * @param num the numerator
     * @param den the denominator
     */
    public record Fraction(long num, long den) {
        /**
         * Makes a whole number.
         *
         * @param n the whole number
         * @return the fraction n over 1
         */
        public static Fraction of(long n) {
            return new Fraction(n, 1);
        }

        /**
         * Gets the value as a double.
         *
         * @return the numerator divided by the denominator
         */
        public double toDouble() {
            return (double) num / den;
        }
    }

    /**
     * Result of a double solve. The arrays are empty unless the status is optimal.
     *
     * @param status the outcome
     * @param x the solution
     * @param objective the objective value
     * @param slack the slack of each row
     * @param dual the shadow price of each row
     * @param reducedCost the reduced cost of each variable
     */
    public record Result(Status status, double[] x, double objective, double[] slack, double[] dual,
            double[] reducedCost) {
    }

    /**
     * Result of an exact solve. The arrays are empty unless the status is optimal.
     *
     * @param status the outcome
     * @param x the solution
     * @param objective the objective value
     * @param slack the slack of each row
     * @param dual the shadow price of each row
     * @param reducedCost the reduced cost of each variable
     */
    public record ExactResult(Status status, Fraction[] x, Fraction objective, Fraction[] slack, Fraction[] dual,
            Fraction[] reducedCost) {
    }

    /**
     * One tableau: (rows+1)*(cols+1) cells, row-major; the last row is the cost row.
     *
     * @param phase 1 or 2
     * @param rows the number of constraint rows
     * @param cols the number of columns
     * @param cells the cells, row-major
     * @param entering the entering column, or -1
     * @param leaving the leaving row, or -1
     */
    public record Step(int phase, int rows, int cols, Fraction[] cells, long entering, long leaving) {
    }

    private static void shape(String function, int n, int m, int a, int r) {
        if (n < 1 || n > MAX || m < 1 || m > MAX) {
            throw Native.rejected(function, "n", "n and m must be 1 to 64");
        }
        Native.length("a", a, (long) n * m);
        Native.length("relations", r, m);
    }

    private static int[] codes(Relation[] relations) {
        int[] out = new int[relations.length];
        for (int i = 0; i < out.length; i++) {
            out[i] = relations[i].code;
        }
        return out;
    }

    private static MemorySegment ints(Arena arena, int[] v) {
        MemorySegment s = arena.allocate(Math.max(1, v.length) * 4L, 4);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_INT, 0, v.length);
        return s;
    }

    private static MemorySegment longs(Arena arena, long count) {
        return arena.allocate(Math.max(1, count) * 8L, 8);
    }

    private static MemorySegment part(Arena arena, Fraction[] v, boolean num) {
        MemorySegment s = longs(arena, v.length);
        for (int i = 0; i < v.length; i++) {
            s.setAtIndex(ValueLayout.JAVA_LONG, i, num ? v[i].num() : v[i].den());
        }
        return s;
    }

    private static Fraction[] join(MemorySegment n, MemorySegment d, int count) {
        Fraction[] out = new Fraction[count];
        for (int i = 0; i < count; i++) {
            out[i] = new Fraction(n.getAtIndex(ValueLayout.JAVA_LONG, i), d.getAtIndex(ValueLayout.JAVA_LONG, i));
        }
        return out;
    }

    private static double[] read(MemorySegment s, int count) {
        double[] out = new double[count];
        MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0, out, 0, count);
        return out;
    }

    /**
     * Solves with doubles.
     *
     * @param sense maximize or minimize
     * @param c objective coefficients, n values
     * @param a constraint matrix, m*n values, row-major
     * @param relations one relation per row
     * @param b right sides, m values
     * @return the result
     * @throws FiniteMathException when an input is invalid
     */
    public static Result solve(Sense sense, double[] c, double[] a, Relation[] relations, double[] b) {
        int n = c.length;
        int m = b.length;
        shape("lpSolve", n, m, a.length, relations.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment status = arena.allocate(4, 4);
            MemorySegment x = Native.output(arena, n, 8);
            MemorySegment obj = Native.output(arena, 1, 8);
            MemorySegment slack = Native.output(arena, m, 8);
            MemorySegment dual = Native.output(arena, m, 8);
            MemorySegment rc = Native.output(arena, n, 8);
            int code = Native.call("rm_finite_lp_solve", "illppppppppppp", sense.code, (long) n, (long) m,
                    Native.input(arena, c), Native.input(arena, a), ints(arena, codes(relations)),
                    Native.input(arena, b), status, x, obj, slack, dual, rc, detail);
            Native.check("lpSolve", code, detail);
            int s = status.get(ValueLayout.JAVA_INT, 0);
            if (s != 0) {
                return new Result(Status.values()[s], new double[0], 0, new double[0], new double[0], new double[0]);
            }
            return new Result(Status.OPTIMAL, read(x, n), obj.get(ValueLayout.JAVA_DOUBLE, 0), read(slack, m),
                    read(dual, m), read(rc, n));
        }
    }

    /**
     * Solves in exact fractions.
     *
     * @param sense maximize or minimize
     * @param c objective coefficients, n values
     * @param a constraint matrix, m*n values, row-major
     * @param relations one relation per row
     * @param b right sides, m values
     * @return the result
     * @throws FiniteMathException when an input is invalid or a result does not fit 64 bits
     */
    public static ExactResult solveExact(Sense sense, Fraction[] c, Fraction[] a, Relation[] relations, Fraction[] b) {
        int n = c.length;
        int m = b.length;
        shape("lpSolveExact", n, m, a.length, relations.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment status = arena.allocate(4, 4);
            MemorySegment[] o = new MemorySegment[10];
            long[] sizes = {n, n, 1, 1, m, m, m, m, n, n};
            MemorySegment out = arena.allocate(80, 8);
            for (int i = 0; i < 10; i++) {
                o[i] = longs(arena, sizes[i]);
                out.setAtIndex(ValueLayout.ADDRESS, i, o[i]);
            }
            int code = Native.call("rm_finite_lp_solve_exact", "illpppppppppp", sense.code, (long) n, (long) m,
                    part(arena, c, true), part(arena, c, false), part(arena, a, true), part(arena, a, false),
                    ints(arena, codes(relations)), part(arena, b, true), part(arena, b, false), status, out, detail);
            Native.check("lpSolveExact", code, detail);
            int s = status.get(ValueLayout.JAVA_INT, 0);
            if (s != 0) {
                return new ExactResult(Status.values()[s], new Fraction[0], null, new Fraction[0], new Fraction[0],
                        new Fraction[0]);
            }
            return new ExactResult(Status.OPTIMAL, join(o[0], o[1], n), join(o[2], o[3], 1)[0], join(o[4], o[5], m),
                    join(o[6], o[7], m), join(o[8], o[9], n));
        }
    }

    /** Holds the callback and the error that it threw. */
    private static final class Sink {
        Predicate<Step> callback;
        Throwable failure;

        int accept(MemorySegment user, int phase, long rows, long cols, MemorySegment num, MemorySegment den,
                long entering, long leaving) {
            try {
                int count = (int) ((rows + 1) * (cols + 1));
                Fraction[] cells = join(num.reinterpret(count * 8L), den.reinterpret(count * 8L), count);
                return callback.test(new Step(phase, (int) rows, (int) cols, cells, entering, leaving)) ? 1 : 0;
            } catch (Throwable t) {
                failure = t;
                return 1;
            }
        }
    }

    /**
     * Solves and calls the callback for each tableau.
     *
     * @param sense maximize or minimize
     * @param c objective coefficients, n values
     * @param a constraint matrix, m*n values, row-major
     * @param relations one relation per row
     * @param b right sides, m values
     * @param callback gets each tableau; return true to stop (the call then throws). An exception stops the solve
     *     and is thrown again here, never across the C call
     * @return the end state
     * @throws FiniteMathException when an input is invalid or the callback stopped the solve
     */
    public static Status solveSteps(Sense sense, Fraction[] c, Fraction[] a, Relation[] relations, Fraction[] b,
            Predicate<Step> callback) {
        int n = c.length;
        int m = b.length;
        shape("lpSolveSteps", n, m, a.length, relations.length);
        Sink sink = new Sink();
        sink.callback = callback;
        try (Arena arena = Arena.ofConfined()) {
            MethodHandle target;
            try {
                target = MethodHandles.lookup().findVirtual(Sink.class, "accept", MethodType.methodType(int.class,
                        MemorySegment.class, int.class, long.class, long.class, MemorySegment.class,
                        MemorySegment.class, long.class, long.class)).bindTo(sink);
            } catch (ReflectiveOperationException e) {
                throw new IllegalStateException(e);
            }
            MemorySegment stub = Linker.nativeLinker().upcallStub(target, FunctionDescriptor.of(ValueLayout.JAVA_INT,
                    ValueLayout.ADDRESS, ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG,
                    ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG), arena);
            MemorySegment detail = Native.detail(arena);
            MemorySegment status = arena.allocate(4, 4);
            int code = Native.call("rm_finite_lp_solve_steps", "illppppppppppp", sense.code, (long) n, (long) m,
                    part(arena, c, true), part(arena, c, false), part(arena, a, true), part(arena, a, false),
                    ints(arena, codes(relations)), part(arena, b, true), part(arena, b, false), stub,
                    MemorySegment.NULL, status, detail);
            if (sink.failure != null) {
                if (sink.failure instanceof RuntimeException r) {
                    throw r;
                }
                if (sink.failure instanceof Error e) {
                    throw e;
                }
                throw new IllegalStateException(sink.failure);
            }
            Native.check("lpSolveSteps", code, detail);
            return Status.values()[status.get(ValueLayout.JAVA_INT, 0)];
        }
    }
}
