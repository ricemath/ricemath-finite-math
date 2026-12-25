package com.ricemath.finitemath;

import java.io.IOException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has neither a Java method nor a named reason in java/README.md. */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String camel(String name) {
        String[] parts = name.split("_");
        StringBuilder out = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            out.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return out.toString();
    }

    private static boolean takesFloat(Method m) {
        for (Class<?> type : m.getParameterTypes()) {
            if (type == float.class || type == float[].class) {
                return true;
            }
        }
        return false;
    }

    /**
     * Runs the check from the repository root.
     *
     * @param args not used
     * @throws IOException when the header or the page cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_finite_math.h"));
        String page = Files.readString(Path.of("java/README.md"));
        Set<String> excepted = new HashSet<>();
        Matcher reasons = Pattern.compile("^- `(rm_finite_\\w+)`: (\\S.*)$", Pattern.MULTILINE).matcher(page);
        while (reasons.find()) {
            excepted.add(reasons.group(1));
        }
        List<Method> methods = new ArrayList<>();
        for (Method m : FiniteMath.class.getDeclaredMethods()) {
            if (Modifier.isPublic(m.getModifiers()) && Modifier.isStatic(m.getModifiers())) {
                methods.add(m);
            }
        }
        Matcher functions = Pattern.compile("^[\\w ]+\\*?\\s?\\*?(rm_finite_\\w+)\\(", Pattern.MULTILINE).matcher(header);
        List<String> missing = new ArrayList<>();
        int count = 0;
        while (functions.find()) {
            String full = functions.group(1);
            count++;
            if (excepted.contains(full)) {
                continue;
            }
            if (full.startsWith("rm_finite_lp_")) {
                String lp = camel(full.substring("rm_finite_lp_".length()));
                boolean has = false;
                for (Method m : LinearProgramming.class.getDeclaredMethods()) {
                    has |= m.getName().equals(lp) && Modifier.isPublic(m.getModifiers());
                }
                if (!has) {
                    missing.add(full);
                }
                continue;
            }
            boolean f32 = full.endsWith("_f32");
            String base = full.substring("rm_finite_".length(), full.length() - (f32 ? 4 : 0));
            String java = camel(base);
            boolean found = false;
            for (Method m : methods) {
                if (m.getName().equals(java) && takesFloat(m) == f32) {
                    found = true;
                }
            }
            if (!found) {
                missing.add(full);
            }
        }
        if (count < 80) {
            missing.add("the header parse found only " + count + " functions");
        }
        if (!missing.isEmpty()) {
            System.out.println("No Java method and no reason in java/README.md for: " + missing);
            System.exit(1);
        }
        System.out.println("CoverageTest ok: " + count + " functions, " + excepted.size() + " with a named reason");
    }
}
