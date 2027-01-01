package com.ricemath.finitemath;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** Calls into the C library. Each call uses its own confined arena, so no memory is kept after the call. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.finite-math.lib";
    static final String ENVIRONMENT = "RICEMATH_FINITE_MATH_LIB";
    private static final String LIBRARY = "ricemath_finite_math_capi";
    private static final long DETAIL_SIZE = 208;
    private static final long FIELD_AT = 48;
    private static final long REASON_AT = 80;
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final Object LOCK = new Object();
    private static volatile SymbolLookup lookup;

    private Native() {
    }

    /** Returns the file name that the loader expects on this system. */
    static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    private static SymbolLookup lookup() {
        SymbolLookup found = lookup;
        if (found == null) {
            synchronized (LOCK) {
                found = lookup;
                if (found == null) {
                    found = load();
                    lookup = found;
                }
            }
        }
        return found;
    }

    private static SymbolLookup load() {
        List<String> tried = new ArrayList<>();
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            SymbolLookup found = fromFile(Path.of(property), tried);
            if (found != null) {
                return found;
            }
        }
        String environment = System.getenv(ENVIRONMENT);
        if (environment != null && !environment.isEmpty()) {
            SymbolLookup found = fromFile(Path.of(environment), tried);
            if (found != null) {
                return found;
            }
        }
        SymbolLookup packed = fromJar(tried);
        if (packed != null) {
            return packed;
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (IllegalArgumentException e) {
            tried.add("the system library path: " + e.getMessage());
        }
        throw new UnsatisfiedLinkError("Cannot load the ricemath finite-math C library. Expected file name: "
                + fileName() + ". Set the system property " + PROPERTY + " or the environment variable "
                + ENVIRONMENT + " to the full path of that file, or put the file in the library path of the system. Tried: "
                + String.join("; ", tried));
    }

    private static SymbolLookup fromFile(Path path, List<String> tried) {
        try {
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IllegalArgumentException e) {
            tried.add(path + ": " + e.getMessage());
            return null;
        }
    }

    /** Canonical resource directory for a JVM platform. */
    static String platform(String osName, String archName) {
        String os = osName.toLowerCase(Locale.ROOT);
        os = os.startsWith("windows") ? "windows"
                : os.equals("mac os x") || os.equals("darwin") ? "macos" : os;
        String arch = archName.toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    private static SymbolLookup fromJar(List<String> tried) {
        String resource = "/native/" + platform(System.getProperty("os.name", ""),
                System.getProperty("os.arch", "")) + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                tried.add("the jar (no " + resource + ")");
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-finite-math");
            Path file = dir.resolve(fileName());
            Arena arena = Arena.ofShared();
            boolean loaded = false;
            try {
                Files.copy(in, file);
                SymbolLookup found = SymbolLookup.libraryLookup(file, arena);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    arena.close();
                    removeExtracted(file, dir);
                }, "ricemath-native-cleanup"));
                loaded = true;
                return found;
            } finally {
                if (!loaded) {
                    arena.close();
                    removeExtracted(file, dir);
                }
            }
        } catch (IOException | IllegalArgumentException e) {
            tried.add("the jar (" + resource + "): " + e.getMessage());
            return null;
        }
    }

    private static void removeExtracted(Path file, Path dir) {
        try {
            Files.deleteIfExists(file);
            Files.deleteIfExists(dir);
        } catch (IOException e) {
            // Retry in file-before-directory order if another process briefly holds the file.
            dir.toFile().deleteOnExit();
            file.toFile().deleteOnExit();
        }
    }

    private static MemoryLayout layout(char c) {
        return switch (c) {
            case 'd' -> ValueLayout.JAVA_DOUBLE;
            case 'f' -> ValueLayout.JAVA_FLOAT;
            case 'i' -> ValueLayout.JAVA_INT;
            case 'l' -> ValueLayout.JAVA_LONG;
            default -> ValueLayout.ADDRESS;
        };
    }

    private static MethodHandle handle(String name, String signature) {
        MethodHandle found = HANDLES.get(name);
        if (found != null) {
            return found;
        }
        MemoryLayout[] arguments = new MemoryLayout[signature.length()];
        for (int i = 0; i < arguments.length; i++) {
            arguments[i] = layout(signature.charAt(i));
        }
        MemorySegment symbol = lookup().find(name).orElseThrow(
                () -> new UnsatisfiedLinkError("The C library has no function " + name));
        MethodHandle made = Linker.nativeLinker().downcallHandle(symbol,
                FunctionDescriptor.of(ValueLayout.JAVA_INT, arguments));
        MethodHandle previous = HANDLES.putIfAbsent(name, made);
        return previous != null ? previous : made;
    }

    /** Calls a C function that returns a status. */
    static int call(String name, String signature, Object... arguments) {
        MethodHandle handle = handle(name, signature);
        try {
            return (int) handle.invokeWithArguments(arguments);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("call of " + name + " failed", t);
        }
    }

    /** Finds a symbol of the C library. */
    static MemorySegment symbol(String name) {
        return lookup().find(name).orElseThrow(
                () -> new UnsatisfiedLinkError("The C library has no function " + name));
    }

    static String version() {
        try {
            MethodHandle handle = Linker.nativeLinker().downcallHandle(
                    lookup().find("rm_finite_version").orElseThrow(
                            () -> new UnsatisfiedLinkError("The C library has no function rm_finite_version")),
                    FunctionDescriptor.of(ValueLayout.ADDRESS));
            MemorySegment text = (MemorySegment) handle.invokeExact();
            return text.reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("call of rm_finite_version failed", t);
        }
    }

    /** Returns a static name from a C helper taking one integer. */
    static String name(String function, int code) {
        try {
            MethodHandle handle = Linker.nativeLinker().downcallHandle(symbol(function),
                    FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT));
            MemorySegment text = (MemorySegment) handle.invokeExact(code);
            return text.reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("call of " + function + " failed", t);
        }
    }

    static MemorySegment detail(Arena arena) {
        return arena.allocate(DETAIL_SIZE, 8);
    }

    static MemorySegment output(Arena arena, long count, long size) {
        return arena.allocate(count * size, 8);
    }

    static MemorySegment input(Arena arena, double[] values) {
        MemorySegment segment = arena.allocate(values.length * 8L, 8);
        MemorySegment.copy(values, 0, segment, ValueLayout.JAVA_DOUBLE, 0, values.length);
        return segment;
    }

    static MemorySegment input(Arena arena, float[] values) {
        MemorySegment segment = arena.allocate(values.length * 4L, 4);
        MemorySegment.copy(values, 0, segment, ValueLayout.JAVA_FLOAT, 0, values.length);
        return segment;
    }

    static MemorySegment input(Arena arena, long[] values) {
        MemorySegment segment = arena.allocate(values.length * 8L, 8);
        MemorySegment.copy(values, 0, segment, ValueLayout.JAVA_LONG, 0, values.length);
        return segment;
    }

    /** Checks a value for the range of uint32_t. */
    static int u32(String field, long value) {
        if (value < 0 || value > 0xFFFF_FFFFL) {
            throw rejected("argument", field, field + " must be in 0 to 4294967295");
        }
        return (int) value;
    }

    /** Checks a dimension. */
    static long dim(String field, int value) {
        if (value < 0) {
            throw rejected("argument", field, field + " must not be negative");
        }
        return value;
    }

    /** Checks the length of an array. */
    static void length(String field, int found, long expected) {
        if (found != expected) {
            throw new FiniteMathException(ErrorKind.LENGTH_MISMATCH, "argument", -1, field,
                    "wrong array length", 3, new long[] {expected, found, 0}, new double[2]);
        }
    }

    static FiniteMathException rejected(String function, String field, String reason) {
        return new FiniteMathException(ErrorKind.INVALID_INPUT, function, -1, field, reason, 0, new long[3],
                new double[2]);
    }

    /** Turns a status of the C library into an exception. */
    static void check(String function, int status, MemorySegment detail) {
        if (status == 0) {
            return;
        }
        ErrorKind kind = ErrorKind.of(status & 255);
        int position = status >= 256 ? (status >> 8) - 1 : -1;
        int set = detail.get(ValueLayout.JAVA_INT, 4);
        long[] counts = {detail.get(ValueLayout.JAVA_LONG, 8), detail.get(ValueLayout.JAVA_LONG, 16),
            detail.get(ValueLayout.JAVA_LONG, 24)};
        double[] values = {detail.get(ValueLayout.JAVA_DOUBLE, 32), detail.get(ValueLayout.JAVA_DOUBLE, 40)};
        String field = detail.asSlice(FIELD_AT, 32).getString(0);
        String reason = detail.asSlice(REASON_AT, 128).getString(0);
        throw new FiniteMathException(kind, function, position, field, reason, set, counts, values);
    }
}
