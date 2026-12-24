package com.ricemath.finitemath;

import java.lang.System.Logger;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.List;
import java.util.Objects;

/** Shared code of the measured overloads and the Propagate methods. It calls the C functions ending in _propagate. */
@SuppressWarnings("restricted")
final class Propagation {
    private static final Logger LOG = System.getLogger("com.ricemath.finitemath");

    private Propagation() {
    }

    /** Splits measured inputs into the value array. */
    static double[] values(Measured... inputs) {
        double[] out = new double[inputs.length];
        for (int i = 0; i < out.length; i++) {
            out[i] = Objects.requireNonNull(inputs[i], "input " + i).value();
        }
        return out;
    }

    /** Splits measured inputs into the standard deviation array. */
    static double[] stdDevs(Measured... inputs) {
        double[] out = new double[inputs.length];
        for (int i = 0; i < out.length; i++) {
            out[i] = inputs[i].stdDev();
        }
        return out;
    }

    private static String noteText(int note) {
        try {
            MethodHandle handle = Linker.nativeLinker().downcallHandle(
                    Native.symbol("rm_finite_math_note_text"),
                    FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT));
            MemorySegment text = (MemorySegment) handle.invokeExact(note);
            return text.reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("call of rm_finite_math_note_text failed", t);
        }
    }

    /**
     * Calls one C propagate function.
     *
     * @param function the Java name of the plain function
     * @param cName the C name of the plain function
     * @param names the names of the real inputs, in order
     * @param value the real input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, row-major, or null for the identity
     * @param tail the integer arguments that follow corr
     * @return the result
     */
    static UncertainResult run(String function, String cName, String[] names, double[] value, double[] stdDev,
            double[] corr, int[] tail) {
        Objects.requireNonNull(value, "value");
        Objects.requireNonNull(stdDev, "stdDev");
        int n = names.length;
        Native.length("value", value.length, n);
        Native.length("stdDev", stdDev.length, n);
        if (corr != null) {
            Native.length("corr", corr.length, (long) n * n);
        }
        StringBuilder signature = new StringBuilder("ppp");
        Object[] args = new Object[3 + tail.length + 5];
        try (Arena arena = Arena.ofConfined()) {
            args[0] = Native.input(arena, value);
            args[1] = Native.input(arena, stdDev);
            args[2] = corr == null ? MemorySegment.NULL : Native.input(arena, corr);
            int at = 3;
            for (int t : tail) {
                signature.append('i');
                args[at++] = t;
            }
            MemorySegment outValue = Native.output(arena, 1, 8);
            MemorySegment outStd = Native.output(arena, 1, 8);
            MemorySegment outNote = Native.output(arena, 1, 4);
            MemorySegment outGrad = Native.output(arena, Math.max(n, 1), 8);
            MemorySegment detail = Native.detail(arena);
            signature.append("ppppp");
            args[at++] = outValue;
            args[at++] = outStd;
            args[at++] = outNote;
            args[at++] = outGrad;
            args[at] = detail;
            int status = Native.call("rm_finite_" + cName + "_propagate", signature.toString(), args);
            Native.check(function, status, detail);
            int note = outNote.get(ValueLayout.JAVA_INT, 0);
            int kind = note & 255;
            String input = "seam";
            if (note >= 256) {
                int position = (note >> 8) - 1;
                if (position >= 0 && position < n) {
                    input = names[position];
                }
            }
            List<UncertaintyWarning> warnings = kind == 1
                    ? List.of(new UncertaintyWarning(UncertaintyWarning.NEAR_LIMIT, input)) : List.of();
            if (kind == 1) {
                LOG.log(Logger.Level.WARNING, "{0}: near_limit({1})", function, input);
            }
            if (kind == 2) {
                return UncertainResult.unavailable(noteText(note), warnings);
            }
            double[] grad = new double[n];
            for (int i = 0; i < n; i++) {
                grad[i] = outGrad.get(ValueLayout.JAVA_DOUBLE, i * 8L);
            }
            return UncertainResult.of(outValue.get(ValueLayout.JAVA_DOUBLE, 0), outStd.get(ValueLayout.JAVA_DOUBLE, 0),
                    grad, warnings);
        }
    }
}
