<?php

declare(strict_types=1);

namespace RiceMath\FluidFittings;

/** The error of a call. It has the fields of the error detail of the C library. */
final class FluidFittingsException extends \RuntimeException
{
    /** Make an error with the kind and the fields of the C error detail. */
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $status = 0,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $argumentPosition = null,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message);
    }
}
