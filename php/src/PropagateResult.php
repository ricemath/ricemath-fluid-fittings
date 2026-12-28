<?php

declare(strict_types=1);

namespace RiceMath\FluidFittings;

/** The result of a correlated propagation: value, standard deviation, note and gradient. */
final readonly class PropagateResult
{
    /**
     * @param list<float> $gradient The derivative of the value for each real input.
     * @param list<string> $warnings
     */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public bool $available,
        public array $gradient,
        public array $warnings,
    ) {
    }
}
