<?php

declare(strict_types=1);

namespace RiceMath\FluidFittings;

/**
 * The result of a call with Measured inputs. When available is false, value and
 * stdDev are NAN. The warnings are texts such as "near_limit: angle".
 */
final readonly class MeasuredResult
{
    /**
     * @param list<string> $warnings
     */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public bool $available,
        public array $warnings,
    ) {
    }
}
