<?php

declare(strict_types=1);

namespace RiceMath\FluidFittings;

/** Find and open the C library. */
final class Library
{
    public const ENV = 'RICEMATH_FLUID_FITTINGS_LIB';

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_fluid_fittings_capi.dll',
            'Darwin' => 'libricemath_fluid_fittings_capi.dylib',
            default => 'libricemath_fluid_fittings_capi.so',
        };
    }

    /**
     * Return the places to try, in order: the environment variable, the folder lib/ of the
     * package, then the name alone (the search of the system).
     *
     * @return list<string>
     */
    public static function candidates(?string $env, string $libDir): array
    {
        $list = [];
        if ($env !== null && $env !== '') {
            $list[] = $env;
        }
        $list[] = rtrim($libDir, '/\\') . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();

        return $list;
    }

    /**
     * Open the first library that loads.
     *
     * @param list<string> $candidates
     */
    public static function open(array $candidates, string $declarations): \FFI
    {
        $tried = [];
        foreach ($candidates as $path) {
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        $names = $tried === [] ? 'nothing' : implode('; ', $tried);

        throw new FluidFittingsException(
            ErrorKind::LibraryNotFound,
            'ricemath fluid fittings: the C library did not load. Tried: ' . $names
                . '. Set ' . self::ENV . ' to the path of the library.',
        );
    }

    /** Open the library with the standard order of places. */
    public static function load(): \FFI
    {
        $env = getenv(self::ENV);
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new FluidFittingsException(ErrorKind::LibraryNotFound, 'declarations.h is missing');
        }

        return self::open(
            self::candidates($env === false ? null : $env, dirname(__DIR__) . '/lib'),
            $declarations,
        );
    }
}
