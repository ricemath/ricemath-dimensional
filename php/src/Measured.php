<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

/** A value and its standard deviation. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev)
    {
    }

    /** A value with no uncertainty. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
