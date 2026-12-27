<?php

declare(strict_types=1);

namespace RiceMath\Dimensional;

use FFI;
use FFI\CData;

/** The link to the C library: loading, calls and the shapes of the C structs. */
final class Native
{
    private static ?FFI $ffi = null;

    /** The file name of the C library on this platform. */
    public static function libraryName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_dimensional_capi.dll',
            'Darwin' => 'libricemath_dimensional_capi.dylib',
            default => 'libricemath_dimensional_capi.so',
        };
    }

    /** The FFI object; the library loads at the first call. */
    public static function ffi(): FFI
    {
        return self::$ffi ??= self::load();
    }

    private static function load(): FFI
    {
        if (!extension_loaded('ffi')) {
            throw DimensionalException::loader('the PHP extension ffi is not loaded; set ffi.enable=1');
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $name = self::libraryName();
        $env = getenv('RICEMATH_DIMENSIONAL_LIB');
        $tried = [];
        $candidates = [];
        if (is_string($env) && $env !== '') {
            $candidates['RICEMATH_DIMENSIONAL_LIB'] = $env;
        }
        $candidates['php/lib'] = dirname(__DIR__) . '/lib/' . $name;
        $candidates['system search'] = $name;
        foreach ($candidates as $label => $path) {
            if ($label !== 'system search' && !is_file($path)) {
                $tried[] = "$label: no file $path";
                continue;
            }
            try {
                return FFI::cdef($declarations, $path);
            } catch (FFI\Exception $e) {
                $tried[] = "$label: $path: " . $e->getMessage();
            }
        }
        throw DimensionalException::loader(
            "cannot load $name; tried " . implode('; ', $tried)
            . '. Set RICEMATH_DIMENSIONAL_LIB to the full path of the library.',
        );
    }

    /**
     * Call a C function that has the error detail as its last argument.
     *
     * @param list<mixed> $args
     */
    public static function call(string $function, array $args): void
    {
        $ffi = self::ffi();
        $detail = $ffi->new('rm_dimensional_error_detail');
        $args[] = FFI::addr($detail);
        $code = $ffi->$function(...$args);
        if ($code !== 0) {
            throw DimensionalException::fromDetail($code, $detail);
        }
    }

    /**
     * Call a function with real inputs and one real output.
     *
     * @param list<float> $args
     */
    public static function scalar(string $function, string $type, array $args): float
    {
        $out = self::ffi()->new($type);
        $args[] = FFI::addr($out);
        self::call($function, $args);
        return (float) $out->cdata;
    }

    /**
     * Call a function with measured inputs and one measured output.
     *
     * @param list<Measured> $inputs
     */
    public static function measured(string $function, string $type, array $inputs): UncertainResult
    {
        $ffi = self::ffi();
        $args = [];
        foreach ($inputs as $m) {
            $c = $ffi->new($type);
            $c->value = $m->value;
            $c->std_dev = $m->stdDev;
            $args[] = $c;
        }
        $out = $ffi->new(str_replace('rm_measured', 'rm_measured_out', $type));
        $args[] = FFI::addr($out);
        self::call($function, $args);
        return new UncertainResult((float) $out->value, (float) $out->std_dev, $out->note);
    }

    /**
     * Call a propagate function.
     *
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<float|list<float>>|null $corr n by n, as rows or as one flat list
     */
    public static function propagate(
        string $function,
        int $count,
        array $value,
        array $stdDev,
        ?array $corr,
    ): UncertainResult {
        if (count($value) !== $count || count($stdDev) !== $count) {
            throw new DimensionalException(
                ErrorKind::InvalidInput,
                count($value) !== $count ? 'value' : 'std_dev',
                "expected $count numbers",
            );
        }
        $ffi = self::ffi();
        $v = self::numbers($value, 'double');
        $s = self::numbers($stdDev, 'double');
        $c = null;
        if ($corr !== null) {
            $flat = [];
            array_walk_recursive($corr, static function ($x) use (&$flat): void {
                $flat[] = $x;
            });
            $c = self::numbers($flat, 'double');
        }
        $value0 = $ffi->new('double');
        $std0 = $ffi->new('double');
        $note = $ffi->new('int32_t');
        $grad = $ffi->new('double[' . max(1, $count) . ']');
        self::call($function, [
            $v, $s, $c, FFI::addr($value0), FFI::addr($std0), FFI::addr($note), $grad,
        ]);
        $gradient = [];
        for ($i = 0; $i < $count; $i++) {
            $gradient[] = (float) $grad[$i];
        }
        return new UncertainResult((float) $value0->cdata, (float) $std0->cdata, $note->cdata, $gradient);
    }

    /**
     * A C array of numbers; a length of 0 still gives a valid pointer.
     *
     * @param list<int|float> $values
     */
    public static function numbers(array $values, string $type): CData
    {
        $array = self::ffi()->new($type . '[' . max(1, count($values)) . ']');
        foreach (array_values($values) as $i => $x) {
            $array[$i] = $x;
        }
        return $array;
    }

    /**
     * A C array of dimensions.
     *
     * @param list<Dimension> $vars
     */
    public static function dimensions(array $vars): CData
    {
        $array = self::ffi()->new('rm_dimensional_dimension[' . max(1, count($vars)) . ']');
        foreach (array_values($vars) as $i => $d) {
            self::fillDimension($array[$i], $d);
        }
        return $array;
    }

    /** Copy a dimension into a C struct. */
    public static function fillDimension(CData $c, Dimension $d): void
    {
        foreach ($d->exponents as $k => $e) {
            $c->exponents[$k] = $e;
        }
    }

    /** Read a dimension from a C struct. */
    public static function readDimension(CData $c): Dimension
    {
        $e = [];
        for ($k = 0; $k < 7; $k++) {
            $e[] = $c->exponents[$k];
        }
        return new Dimension($e);
    }

    /** A C struct for a dimension. */
    public static function dimension(Dimension $d): CData
    {
        $c = self::ffi()->new('rm_dimensional_dimension');
        self::fillDimension($c, $d);
        return $c;
    }

    /** A C struct for a rational. */
    public static function rational(Rational $r): CData
    {
        $c = self::ffi()->new('rm_dimensional_rational');
        $c->num = $r->num;
        $c->den = $r->den;
        return $c;
    }

    /** A C array of rationals. @param list<Rational> $values */
    public static function rationals(array $values): CData
    {
        $array = self::ffi()->new('rm_dimensional_rational[' . max(1, count($values)) . ']');
        foreach (array_values($values) as $i => $r) {
            $array[$i]->num = $r->num;
            $array[$i]->den = $r->den;
        }
        return $array;
    }

    /** Read a rational from a C struct. */
    public static function readRational(CData $c): Rational
    {
        return new Rational($c->num, $c->den);
    }

    /** Read a named number from a C struct. */
    public static function readNumber(CData $c): NamedNumber
    {
        $factors = [];
        for ($i = 0; $i < $c->factor_count; $i++) {
            $f = $c->factors[$i];
            $factors[] = new Factor(self::readDimension($f->dimension), $f->exponent, FFI::string($f->name));
        }
        return new NamedNumber(
            FFI::string($c->symbol),
            FFI::string($c->name),
            FFI::string($c->function),
            FFI::string($c->definition),
            $c->denominator,
            $factors,
        );
    }
}
