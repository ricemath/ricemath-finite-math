package com.ricemath.finitemath;

import java.io.IOException;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Checks the order of the loader and the message when no library loads. */
public final class LoaderTest {
    private LoaderTest() {
    }

    private static String run(String property, String environment) throws IOException, InterruptedException {
        List<String> command = new ArrayList<>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        if (property != null) {
            command.add("-Dricemath.finite-math.lib=" + property);
        }
        command.add("-cp");
        command.add(System.getProperty("java.class.path"));
        command.add("com.ricemath.finitemath.LoaderTest");
        command.add("probe");
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_FINITE_MATH_LIB");
        builder.environment().remove("LD_LIBRARY_PATH");
        if (environment != null) {
            builder.environment().put("RICEMATH_FINITE_MATH_LIB", environment);
        }
        Process process = builder.start();
        String output = new String(process.getInputStream().readAllBytes());
        process.waitFor();
        return output;
    }

    /**
     * Runs the check, or the probe in the child process.
     *
     * @param args {@code probe} in the child process
     * @throws IOException when the child process cannot start
     * @throws InterruptedException when the wait is interrupted
     */
    public static void main(String[] args) throws IOException, InterruptedException {
        if (args.length > 0) {
            try {
                System.out.println("LOADED " + FiniteMath.version());
            } catch (UnsatisfiedLinkError e) {
                System.out.println(e.getMessage());
            }
            return;
        }
        String library = System.getProperty("ricemath.finite-math.lib", System.getenv("RICEMATH_FINITE_MATH_LIB"));
        if (library == null) {
            System.out.println("LoaderTest needs the library file in the property or the environment variable");
            System.exit(1);
        }
        String viaProperty = run(library, null);
        String viaEnvironment = run(null, library);
        String bad = run("/nonexistent/none.so", "/nonexistent/none2.so");
        boolean ok = viaProperty.startsWith("LOADED ") && viaEnvironment.startsWith("LOADED ");
        // The system library path may hold the library: then the probe loads it and the message is not needed.
        if (!bad.startsWith("LOADED ")) {
            ok &= bad.contains("ricemath.finite-math.lib") && bad.contains("RICEMATH_FINITE_MATH_LIB")
                    && bad.contains(System.mapLibraryName("ricemath_finite_math_capi"));
        }
        if (!ok) {
            System.out.println("FAILED: " + viaProperty + viaEnvironment + bad);
            System.exit(1);
        }
        System.out.println("LoaderTest ok");
    }
}
