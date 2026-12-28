<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

/** The seven exponents of a dimension, in the order M L T I Theta N J. */
final readonly class Dimension
{
    /** @param list<int> $exponents seven whole numbers */
    public function __construct(public array $exponents)
    {
        if (count($exponents) !== 7) {
            throw new \InvalidArgumentException('a dimension has 7 exponents');
        }
    }

    public function toString(): string
    {
        return implode(',', $this->exponents);
    }
}
