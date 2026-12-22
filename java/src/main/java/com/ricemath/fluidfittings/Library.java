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

    static String fileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return "ricemath_fluid_fittings_capi.dll";
        }
        if (os.contains("mac")) {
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
        try (InputStream in = Library.class.getResourceAsStream("/native/" + fileName())) {
            if (in != null) {
                Path dir = Files.createTempDirectory("ricemath-fluid-fittings");
                Path file = dir.resolve(fileName());
                Files.copy(in, file);
                file.toFile().deleteOnExit();
                dir.toFile().deleteOnExit();
                return SymbolLookup.libraryLookup(file, Arena.global());
            }
        } catch (IOException | RuntimeException e) {
            throw failure(e);
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (RuntimeException e) {
            throw failure(e);
        }
    }

    private static IllegalStateException failure(Exception cause) {
        return new IllegalStateException("cannot load the C library: set the system property "
                + PROPERTY + " or the environment variable " + ENVIRONMENT
                + " to the file " + fileName(), cause);
    }

    static MemorySegment find(String symbol) {
        return LOOKUP.find(symbol).orElseThrow(
                () -> new IllegalStateException("the C library has no function " + symbol));
    }
}
