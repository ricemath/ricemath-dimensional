<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

/** One factor of a named number. */
final readonly class Factor
{
    public function __construct(
        public Dimension $dimension,
        public int $exponent,
        public string $name,
    ) {
    }
}
