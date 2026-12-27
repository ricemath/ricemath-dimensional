<?php

declare(strict_types=1);

// Given the replay data of the Java tests, when each row runs, then it agrees at the same tolerance.
require __DIR__ . '/bootstrap.php';

use RiceMath\Dimensional\Dimension;
use RiceMath\Dimensional\Dimensional;
use RiceMath\Dimensional\DimensionalException;
use RiceMath\Dimensional\ErrorKind;

$dir = $argv[1] ?? dirname(__DIR__, 2) . '/tests/fixtures';
$replayed = [];

function number(string $text): float
{
    return match (strtolower($text)) {
        'nan' => NAN,
        'inf', '+inf', 'infinity' => INF,
        '-inf', '-infinity' => -INF,
        default => (float) $text,
    };
}

function errorText(DimensionalException $x): string
{
    return $x->kind === ErrorKind::NoValue ? 'NoValue' : 'InvalidInput:' . $x->field;
}

/** @return list<list<string>> the rows of a replay file */
function rows(string $path): array
{
    $result = [];
    foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
            continue;
        }
        $result[] = explode("\t", $line);
    }
    return $result;
}

foreach (['values.tsv' => false, 'values_f32.tsv' => true] as $file => $single) {
    $eps = $single ? 2.0 ** -23 : 2.0 ** -52;
    $tiny = $single ? 2.0 ** -126 : PHP_FLOAT_MIN;
    foreach (rows("$dir/$file") as $c) {
        $method = Headers::method('rm_dimensional_' . $c[0]) . ($single ? 'F32' : '');
        $args = array_map('number', explode(',', $c[1]));
        $replayed[$c[0]] = true;
        try {
            $y = Dimensional::$method(...$args);
            if ($c[2] !== '-') {
                Check::that(false, "$file {$c[0]}({$c[1]}): expected error {$c[2]}");
                continue;
            }
            $o = (float) $c[3];
            $bound = (float) $c[5] * ($eps * (float) $c[4] + $tiny);
            Check::that(abs($y - $o) <= $bound, "$file {$c[0]}({$c[1]}): value $y differs from $o");
        } catch (DimensionalException $x) {
            Check::that(errorText($x) === $c[2], "$file {$c[0]}({$c[1]}): error " . errorText($x) . " but the file has {$c[2]}");
        }
    }
}

/** @return list<Dimension> */
function variables(array $p, int $n): array
{
    $vars = [];
    for ($i = 0; $i < $n; $i++) {
        $vars[] = new Dimension(array_map('intval', array_slice($p, 1 + 7 * $i, 7)));
    }
    return $vars;
}

function runExact(string $function, string $text): string
{
    $p = explode(',', $text);
    $n = (int) $p[0];
    switch ($function) {
        case 'rank':
            return (string) Dimensional::rank(variables($p, $n));
        case 'product_dimension':
            $exp = array_map('intval', array_slice($p, 1 + 7 * $n));
            return Dimensional::productDimension(variables($p, $n), $exp)->toString();
        case 'nullspace_basis':
            $rows = Dimensional::nullspaceBasis(variables($p, $n));
            return implode(',', array_merge([count($rows)], ...$rows));
        case 'default_repeating':
            $r = Dimensional::defaultRepeating(variables($p, $n));
            return implode(',', array_merge([count($r)], $r));
        case 'pi_groups':
            $count = (int) $p[1 + 7 * $n];
            $rep = array_map('intval', array_slice($p, 2 + 7 * $n, $count));
            $g = Dimensional::piGroups(variables($p, $n), $rep);
            $out = [count($g)];
            foreach ($g as $row) {
                foreach ($row as $r) {
                    $out[] = $r->den === 1 ? (string) $r->num : $r->num . '/' . $r->den;
                }
            }
            return implode(',', $out);
        case 'format_dimension':
            return Dimensional::formatDimension(new Dimension(array_map('intval', array_slice($p, 0, 7))));
        case 'parse_dimension':
            return Dimensional::parseDimension($text)->toString();
        case 'find':
            return Dimensional::find($text)->function;
        case 'catalog':
            $x = Dimensional::catalog((int) $text);
            $f = [];
            foreach ($x->factors as $factor) {
                $f[] = $factor->name . ':' . $factor->exponent . ':' . $factor->dimension->toString();
            }
            return "{$x->symbol}|{$x->name}|{$x->function}|{$x->definition}|{$x->denominator}|" . implode(';', $f);
        default:
            throw new LogicException("unknown function $function");
    }
}

$skipped = 0;
foreach (rows("$dir/exact.tsv") as $c) {
    if ($c[2] === 'InvalidInput:out' || $c[2] === 'InvalidInput:buf') {
        // The package sizes the output itself, so a caller cannot give a short buffer.
        $skipped++;
        continue;
    }
    $replayed[$c[0]] = true;
    try {
        $got = runExact($c[0], $c[1]);
        if ($c[2] !== '-') {
            Check::that(false, "exact.tsv {$c[0]}({$c[1]}): expected error {$c[2]}");
        } else {
            Check::that($got === $c[3], "exact.tsv {$c[0]}({$c[1]}): got $got but the file has {$c[3]}");
        }
    } catch (DimensionalException $x) {
        Check::that(errorText($x) === $c[2], "exact.tsv {$c[0]}({$c[1]}): error " . errorText($x) . " but the file has {$c[2]}");
    }
}
Check::that(Check::$count > 1000, 'too few rows replayed: ' . Check::$count);

// A function with no replay data is named here with the reason; it is not a failure.
foreach (Headers::functions() as $function) {
    $short = substr($function, strlen('rm_dimensional_'));
    $base = preg_replace('/(_f32)?(_u|_propagate)?$/', '', $short);
    $plain = str_ends_with($short, '_f32') ? substr($short, 0, -4) : $short;
    if (!isset($replayed[$plain]) && !isset($replayed[$short])) {
        $why = str_ends_with($short, '_u') || str_ends_with($short, '_propagate')
            ? 'the replay files hold plain calls only; the uncertain forms have their own checks in errors.php'
            : 'the replay files have no row for it';
        echo "no replay data: $short ($why)\n";
    }
}
echo "skipped $skipped buffer-size rows\n";
Check::finish('replay');
