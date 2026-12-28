<?php

declare(strict_types=1);

namespace RiceMath\FluidFittings;

/** The kind of an error of the C library. */
enum ErrorKind: string
{
    case InvalidInput = 'invalid_input';
    case NoValue = 'no_value';
    case NoConvergence = 'no_convergence';
    case NullPointer = 'null_pointer';
    case Panic = 'panic';
    case UnknownError = 'unknown_error';
    case Unavailable = 'unavailable';
    case LibraryNotFound = 'library_not_found';

    /** Return the kind of a status code of the C library (the code and 255). */
    public static function fromCode(int $code): self
    {
        return match ($code & 255) {
            1 => self::InvalidInput,
            2 => self::NoValue,
            3 => self::NoConvergence,
            4 => self::NullPointer,
            5 => self::Panic,
            default => self::UnknownError,
        };
    }
}
