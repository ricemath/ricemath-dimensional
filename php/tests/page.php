<?php

declare(strict_types=1);

// Given php/README.md, when it is read, then it has a line for each function and the package facts.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
Check::that(!str_contains($page, 'in preparation'), 'the page still says in preparation');
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $banned) {
    $line = '';
    foreach (explode("\n", $page) as $l) {
        if (str_contains($l, $banned) && !str_contains($l, 'not on') && !str_contains($l, 'not ')) {
            $line = $l;
        }
    }
    Check::that($line === '', "the page says: $line");
}
foreach (['## Release notes', 'ffi.enable', 'preload', 'RICEMATH_DIMENSIONAL_LIB', 'path repository'] as $word) {
    Check::that(str_contains($page, $word), "the page lacks $word");
}
$left = Headers::left();
$table = (string) substr($page, (int) strpos($page, '<!-- gen_php:table begin -->'));
$table = substr($table, 0, (int) strpos($table, '<!-- gen_php:table end -->'));
Check::that(substr_count($table, "\n| ") > 0, 'the table is empty');
foreach (Headers::functions() as $function) {
    $method = Headers::method($function);
    if (isset($left[$function])) {
        Check::that(str_contains($page, $function), "$function is not named as left out");
        continue;
    }
    Check::that(str_contains($table, "`$method`"), "no table line for $method");
}
Check::finish('page');
