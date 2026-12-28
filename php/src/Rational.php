<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

/** An exact fraction. */
final readonly class Rational
{
    public function __construct(public int $num, public int $den)
    {
    }

    public function toString(): string
    {
        return $this->num . '/' . $this->den;
    }
}
