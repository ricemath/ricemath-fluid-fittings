package com.ricemath.fluidfittings;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.MemorySegment;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;

/** Finds and loads the C library. */
final class Library {
    static final String PROPERTY = "ricemath.fluid-fittings.lib";
    static final String ENVIRONMENT = "RICEMATH_FLUID_FITTINGS_LIB";
    private static final SymbolLookup LOOKUP = open();

    private Library() {
    }

    static String platform() {
        String os = System.getProperty("os.name", "unknown").toLowerCase(Locale.ROOT);
        if (os.startsWith("mac") || os.equals("darwin")) {
            os = "macos";
        } else if (os.startsWith("windows")) {
            os = "windows";
        }
        String arch = System.getProperty("os.arch", "unknown").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x64" -> "x86_64";
            case "arm64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    static String fileName() {
        String platform = platform();
        if (platform.startsWith("windows-")) {
            return "ricemath_fluid_fittings_capi.dll";
        }
        if (platform.startsWith("macos-")) {
            return "libricemath_fluid_fittings_capi.dylib";
        }
        return "libricemath_fluid_fittings_capi.so";
    }

    // FFM loads only the selected native library for the process lifetime.
    @SuppressWarnings("restricted")
    private static SymbolLookup open() {
        String named = System.getProperty(PROPERTY);
        if (named == null || named.isEmpty()) {
            named = System.getenv(ENVIRONMENT);
        }
        if (named != null && !named.isEmpty()) {
            return SymbolLookup.libraryLookup(Path.of(named), Arena.global());
        }
        Path dir = null;
        Path file = null;
        Arena arena = Arena.ofShared();
        try (InputStream in = Library.class.getResourceAsStream(
                "/native/" + platform() + "/" + fileName())) {
            if (in == null) {
                throw new IOException("jar has no native library for " + platform());
            }
            dir = Files.createTempDirectory("ricemath-fluid-fittings-");
            file = dir.resolve(fileName());
            Files.copy(in, file);
            SymbolLookup lookup = SymbolLookup.libraryLookup(file, arena);
            Path library = file;
            Path directory = dir;
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                // Unload before deletion, including on Windows where a loaded DLL is locked.
                arena.close();
                try {
                    Files.deleteIfExists(library);
                    Files.deleteIfExists(directory);
                } catch (IOException e) {
                    throw failure(e);
                }
            }, "fluid-fittings-cleanup"));
            return lookup;
        } catch (IOException | RuntimeException | UnsatisfiedLinkError e) {
            arena.close();
            try {
                if (file != null) {
                    Files.deleteIfExists(file);
                }
                if (dir != null) {
                    Files.deleteIfExists(dir);
                }
            } catch (IOException cleanup) {
                e.addSuppressed(cleanup);
            }
            throw failure(e);
        }
    }

    private static IllegalStateException failure(Throwable cause) {
        return new IllegalStateException("cannot load the C library for " + platform()
                + ": set the system property " + PROPERTY + " or the environment variable "
                + ENVIRONMENT + " to the file " + fileName(), cause);
    }

    static MemorySegment find(String symbol) {
        return LOOKUP.find(symbol).orElseThrow(
                () -> new IllegalStateException("the C library has no function " + symbol));
    }
}
