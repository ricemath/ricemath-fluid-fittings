<?php

declare(strict_types=1);

namespace RiceMath\FluidFittings;

/** A value with its standard deviation. */
final readonly class Measured
{
    /** Make a value with a standard deviation (0 or more). */
    public function __construct(public float $value, public float $stdDev)
    {
    }

    /** Make a value that you know exactly: its standard deviation is 0. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
