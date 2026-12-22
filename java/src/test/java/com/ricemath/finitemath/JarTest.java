package com.ricemath.finitemath;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;

/** Checks bundled loading, platform diagnostics and process-exit cleanup. */
public final class JarTest {
    private JarTest() {
    }

    /**
     * Runs a fresh VM without library overrides, or probes that VM's loader.
     *
     * @param args probe mode in the child VM
     * @throws Exception when a child fails or leaves extracted files behind
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            if (args[0].equals("missing")) {
                System.setProperty("os.arch", "missing");
                try {
                    FiniteMath.version();
                    throw new AssertionError("missing platform loaded");
                } catch (UnsatisfiedLinkError e) {
                    if (!e.getMessage().contains(Native.platform(System.getProperty("os.name"), "missing"))
                            || !e.getMessage().contains("ricemath.finite-math.lib")) {
                        throw new AssertionError(e);
                    }
                }
            } else {
                System.out.println("LOADED " + FiniteMath.version());
                try (var paths = Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                    Path extracted = paths.findFirst().orElseThrow(() -> new AssertionError("no extraction"));
                    if (Files.getFileStore(extracted).supportsFileAttributeView("posix")) {
                        for (var permission : Files.getPosixFilePermissions(extracted)) {
                            if (permission.name().startsWith("GROUP_") || permission.name().startsWith("OTHERS_")) {
                                throw new AssertionError("extraction directory is not private");
                            }
                        }
                    }
                }
            }
            return;
        }
        for (String[] row : new String[][] {
                {"Linux", "amd64", "linux-x86_64"}, {"Linux", "aarch64", "linux-aarch64"},
                {"Mac OS X", "x86_64", "macos-x86_64"}, {"Mac OS X", "arm64", "macos-aarch64"},
                {"Windows 11", "amd64", "windows-x86_64"}, {"Windows 11", "arm64", "windows-aarch64"}}) {
            if (!Native.platform(row[0], row[1]).equals(row[2])) {
                throw new AssertionError("platform mapping: " + row[0] + " " + row[1]);
            }
        }
        Path root = Files.createTempDirectory("finite-math-jar-test");
        try {
            for (String mode : List.of("load", "missing")) {
                List<String> command = new ArrayList<>(List.of(
                        Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                        "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
                        "-Djava.io.tmpdir=" + root, "-cp", System.getProperty("java.class.path"),
                        JarTest.class.getName(), mode));
                ProcessBuilder builder = new ProcessBuilder(command).inheritIO();
                for (String key : List.of("RICEMATH_FINITE_MATH_LIB", "LD_LIBRARY_PATH",
                        "DYLD_LIBRARY_PATH", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS")) {
                    builder.environment().remove(key);
                }
                Process process = builder.start();
                if (!process.waitFor(20, TimeUnit.SECONDS)) {
                    process.destroyForcibly();
                    throw new AssertionError("loader probe timed out");
                }
                if (process.exitValue() != 0) {
                    throw new AssertionError("loader probe failed: " + mode);
                }
                try (var paths = Files.list(root)) {
                    if (paths.findAny().isPresent()) {
                        throw new AssertionError("extracted library was not removed");
                    }
                }
            }
        } finally {
            Files.delete(root);
        }
        System.out.println("JarTest ok");
    }
}
