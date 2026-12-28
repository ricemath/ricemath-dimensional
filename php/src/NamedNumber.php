<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

/** A named dimensionless number of the catalog. */
final readonly class NamedNumber
{
    /** @param list<Factor> $factors */
    public function __construct(
        public string $symbol,
        public string $name,
        public string $function,
        public string $definition,
        public int $denominator,
        public array $factors,
    ) {
    }
}
