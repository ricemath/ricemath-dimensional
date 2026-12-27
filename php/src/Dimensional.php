<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

use FFI;

/** Every function of the C library as a static method. */
final class Dimensional
{
    use GeneratedCalls;

    /** The version text of the C library. */
    public static function version(): string
    {
        return FFI::string(Native::ffi()->rm_dimensional_version());
    }

    /** The number of named numbers in the catalog. */
    public static function catalogLen(): int
    {
        return (int) Native::ffi()->rm_dimensional_catalog_len();
    }

    /** @param list<Dimension> $vars */
    public static function rank(array $vars): int
    {
        $out = Native::ffi()->new('size_t');
        Native::call('rm_dimensional_rank', [Native::dimensions($vars), count($vars), FFI::addr($out)]);
        return (int) $out->cdata;
    }

    /** @param list<Dimension> $vars */
    public static function echelonForm(array $vars): Echelon
    {
        $out = Native::ffi()->new('rm_dimensional_echelon');
        Native::call('rm_dimensional_echelon_form', [Native::dimensions($vars), count($vars), FFI::addr($out)]);
        $rows = [];
        for ($i = 0; $i < 7; $i++) {
            $row = [];
            for ($j = 0; $j < 16; $j++) {
                $row[] = Native::readRational($out->entries[$i][$j]);
            }
            $rows[] = $row;
        }
        $pivots = [];
        for ($i = 0; $i < 7; $i++) {
            $pivots[] = $out->pivots[$i];
        }
        return new Echelon($rows, $pivots, $out->rank, $out->variables);
    }

    /**
     * @param list<Dimension> $vars
     * @param list<int> $exponents
     */
    public static function productDimension(array $vars, array $exponents): Dimension
    {
        $out = Native::ffi()->new('rm_dimensional_dimension');
        Native::call('rm_dimensional_product_dimension', [
            Native::dimensions($vars), count($vars),
            Native::numbers($exponents, 'int64_t'), count($exponents), FFI::addr($out),
        ]);
        return Native::readDimension($out);
    }

    /**
     * @param list<Dimension> $vars
     * @return list<list<int>>
     */
    public static function nullspaceBasis(array $vars): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int64_t[16][16]');
        $count = $ffi->new('size_t');
        Native::call('rm_dimensional_nullspace_basis', [
            Native::dimensions($vars), count($vars), $out, 16, FFI::addr($count),
        ]);
        $rows = [];
        for ($i = 0; $i < $count->cdata; $i++) {
            $row = [];
            for ($j = 0; $j < count($vars); $j++) {
                $row[] = $out[$i][$j];
            }
            $rows[] = $row;
        }
        return $rows;
    }

    /**
     * @param list<Dimension> $vars
     * @return list<int>
     */
    public static function defaultRepeating(array $vars): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('size_t[16]');
        $count = $ffi->new('size_t');
        Native::call('rm_dimensional_default_repeating', [
            Native::dimensions($vars), count($vars), $out, 16, FFI::addr($count),
        ]);
        return self::sizes($out, (int) $count->cdata);
    }

    /**
     * @param list<Dimension> $vars
     * @param list<int> $order
     * @return list<int>
     */
    public static function repeatingByPreference(array $vars, array $order): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('size_t[16]');
        $count = $ffi->new('size_t');
        Native::call('rm_dimensional_repeating_by_preference', [
            Native::dimensions($vars), count($vars),
            Native::numbers($order, 'size_t'), count($order), $out, 16, FFI::addr($count),
        ]);
        return self::sizes($out, (int) $count->cdata);
    }

    /**
     * @param list<Dimension> $vars
     * @param list<int> $repeating
     */
    public static function isRepeatingSet(array $vars, array $repeating): bool
    {
        $out = Native::ffi()->new('size_t');
        Native::call('rm_dimensional_is_repeating_set', [
            Native::dimensions($vars), count($vars),
            Native::numbers($repeating, 'size_t'), count($repeating), FFI::addr($out),
        ]);
        return $out->cdata !== 0;
    }

    /**
     * @param list<Dimension> $vars
     * @param list<int> $repeating
     * @return list<list<Rational>>
     */
    public static function piGroups(array $vars, array $repeating): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_dimensional_rational[16][16]');
        $count = $ffi->new('size_t');
        Native::call('rm_dimensional_pi_groups', [
            Native::dimensions($vars), count($vars),
            Native::numbers($repeating, 'size_t'), count($repeating), $out, 16, FFI::addr($count),
        ]);
        $rows = [];
        for ($i = 0; $i < $count->cdata; $i++) {
            $row = [];
            for ($j = 0; $j < count($vars); $j++) {
                $row[] = Native::readRational($out[$i][$j]);
            }
            $rows[] = $row;
        }
        return $rows;
    }

    public static function dimensionProduct(Dimension $a, Dimension $b): Dimension
    {
        return self::dimensionPair('rm_dimensional_dimension_product', $a, $b);
    }

    public static function dimensionQuotient(Dimension $a, Dimension $b): Dimension
    {
        return self::dimensionPair('rm_dimensional_dimension_quotient', $a, $b);
    }

    public static function dimensionPower(Dimension $a, int $k): Dimension
    {
        $out = Native::ffi()->new('rm_dimensional_dimension');
        Native::call('rm_dimensional_dimension_power', [
            FFI::addr(Native::dimension($a)), $k, FFI::addr($out),
        ]);
        return Native::readDimension($out);
    }

    public static function rationalNew(int $num, int $den): Rational
    {
        $out = Native::ffi()->new('rm_dimensional_rational');
        Native::call('rm_dimensional_rational_new', [$num, $den, FFI::addr($out)]);
        return Native::readRational($out);
    }

    public static function rationalCheckedAdd(Rational $a, Rational $b): Rational
    {
        return self::rationalPair('rm_dimensional_rational_checked_add', $a, $b);
    }

    public static function rationalCheckedSub(Rational $a, Rational $b): Rational
    {
        return self::rationalPair('rm_dimensional_rational_checked_sub', $a, $b);
    }

    public static function rationalCheckedMul(Rational $a, Rational $b): Rational
    {
        return self::rationalPair('rm_dimensional_rational_checked_mul', $a, $b);
    }

    public static function rationalCheckedDiv(Rational $a, Rational $b): Rational
    {
        return self::rationalPair('rm_dimensional_rational_checked_div', $a, $b);
    }

    public static function rationalCheckedNeg(Rational $a): Rational
    {
        $out = Native::ffi()->new('rm_dimensional_rational');
        Native::call('rm_dimensional_rational_checked_neg', [
            FFI::addr(Native::rational($a)), FFI::addr($out),
        ]);
        return Native::readRational($out);
    }

    public static function formatDimension(Dimension $d): string
    {
        $ffi = Native::ffi();
        $buf = $ffi->new('char[99]');
        $len = $ffi->new('size_t');
        Native::call('rm_dimensional_format_dimension', [
            FFI::addr(Native::dimension($d)), $buf, 99, FFI::addr($len),
        ]);
        return FFI::string($buf);
    }

    public static function parseDimension(string $text): Dimension
    {
        $out = Native::ffi()->new('rm_dimensional_dimension');
        Native::call('rm_dimensional_parse_dimension', [$text, strlen($text), FFI::addr($out)]);
        return Native::readDimension($out);
    }

    public static function find(string $symbol): NamedNumber
    {
        $out = Native::ffi()->new('rm_dimensional_number');
        Native::call('rm_dimensional_find', [$symbol, strlen($symbol), FFI::addr($out)]);
        return Native::readNumber($out);
    }

    public static function catalog(int $index): NamedNumber
    {
        $out = Native::ffi()->new('rm_dimensional_number');
        Native::call('rm_dimensional_catalog', [$index, FFI::addr($out)]);
        return Native::readNumber($out);
    }

    /**
     * @param list<Rational> $group
     * @param list<float> $values
     */
    public static function piValue(array $group, array $values): float
    {
        return self::piValueOf('rm_dimensional_pi_value', 'double', $group, $values);
    }

    /**
     * @param list<Rational> $group
     * @param list<float> $values
     */
    public static function piValueF32(array $group, array $values): float
    {
        return self::piValueOf('rm_dimensional_pi_value_f32', 'float', $group, $values);
    }

    /**
     * @param list<Rational> $group
     * @param list<float> $model
     * @param list<float> $prototype
     */
    public static function prototypeValue(array $group, array $model, array $prototype, int $unknown): float
    {
        return self::prototypeOf('rm_dimensional_prototype_value', 'double', $group, [$model, $prototype, $unknown]);
    }

    /**
     * @param list<Rational> $group
     * @param list<float> $model
     * @param list<float> $prototype
     */
    public static function prototypeValueF32(array $group, array $model, array $prototype, int $unknown): float
    {
        return self::prototypeOf('rm_dimensional_prototype_value_f32', 'float', $group, [$model, $prototype, $unknown]);
    }

    /**
     * @param list<Rational> $group
     * @param array{0: list<float>, 1: list<float>, 2: int} $rest
     */
    private static function prototypeOf(string $function, string $type, array $group, array $rest): float
    {
        [$model, $prototype, $unknown] = $rest;
        $out = Native::ffi()->new($type);
        Native::call($function, [
            Native::rationals($group), count($group),
            Native::numbers($model, $type), count($model),
            Native::numbers($prototype, $type), count($prototype),
            $unknown, FFI::addr($out),
        ]);
        return (float) $out->cdata;
    }

    /**
     * @param list<Rational> $group
     * @param list<float> $values
     */
    private static function piValueOf(string $function, string $type, array $group, array $values): float
    {
        $out = Native::ffi()->new($type);
        Native::call($function, [
            Native::rationals($group), count($group),
            Native::numbers($values, $type), count($values), FFI::addr($out),
        ]);
        return (float) $out->cdata;
    }

    private static function dimensionPair(string $function, Dimension $a, Dimension $b): Dimension
    {
        $out = Native::ffi()->new('rm_dimensional_dimension');
        Native::call($function, [
            FFI::addr(Native::dimension($a)), FFI::addr(Native::dimension($b)), FFI::addr($out),
        ]);
        return Native::readDimension($out);
    }

    private static function rationalPair(string $function, Rational $a, Rational $b): Rational
    {
        $out = Native::ffi()->new('rm_dimensional_rational');
        Native::call($function, [
            FFI::addr(Native::rational($a)), FFI::addr(Native::rational($b)), FFI::addr($out),
        ]);
        return Native::readRational($out);
    }

    /** @return list<int> */
    private static function sizes(\FFI\CData $array, int $count): array
    {
        $result = [];
        for ($i = 0; $i < $count; $i++) {
            $result[] = $array[$i];
        }
        return $result;
    }
}
