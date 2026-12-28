<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

/** The reduced row echelon form of a dimension matrix. */
final readonly class Echelon
{
    /**
     * @param list<list<Rational>> $entries 7 rows of 16 entries
     * @param list<int> $pivots 7 pivot columns; -1 where none
     */
    public function __construct(
        public array $entries,
        public array $pivots,
        public int $rank,
        public int $variables,
    ) {
    }
}
