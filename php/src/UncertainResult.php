<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

/** A result with its standard deviation, its note and, for propagate calls, its gradient. */
final readonly class UncertainResult
{
    /**
     * @param list<float> $gradient partial derivatives in input order; empty for a measured call
     */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public array $gradient = [],
    ) {
    }

    /** The note kind: "none", "near_limit" or "unavailable". */
    public function noteText(): string
    {
        return match ($this->note % 256) {
            0 => 'none',
            1 => 'near_limit',
            2 => 'unavailable',
            default => 'unknown',
        };
    }

    /** The zero-based input that the note names, or -1. */
    public function noteInput(): int
    {
        return intdiv($this->note, 256) - 1;
    }
}
