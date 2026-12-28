<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

/** The one exception of the package; it holds the fields of the C error detail. */
final class DimensionalException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $parameter = -1,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($kind->name . ($field === '' ? '' : " at $field") . ': ' . $reason);
    }

    /** Make an exception from a C status code and its detail struct. */
    public static function fromDetail(int $code, \FFI\CData $d): self
    {
        $kind = ErrorKind::tryFrom($code % 256) ?? ErrorKind::UnknownError;
        $set = $d->set;
        return new self(
            $kind,
            \FFI::string($d->field),
            \FFI::string($d->reason),
            intdiv($code, 256) - 1,
            ($set & 1) !== 0 ? $d->expected : null,
            ($set & 2) !== 0 ? $d->found : null,
            ($set & 4) !== 0 ? $d->index : null,
            ($set & 8) !== 0 ? $d->expected_value : null,
            ($set & 16) !== 0 ? $d->found_value : null,
        );
    }

    /** Make an exception for a library that cannot be loaded. */
    public static function loader(string $reason): self
    {
        return new self(ErrorKind::Loader, '', $reason);
    }
}
