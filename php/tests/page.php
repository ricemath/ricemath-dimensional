<?php

declare(strict_types=1);

// Given php/README.md, when it is read, then it has a line for each function and the package facts.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
Check::that(!str_contains($page, 'in preparation'), 'the page still says in preparation');
$command = (int) strpos($page, 'composer require ricemath/dimensional');
$fallback = (int) strpos($page, 'If the registry does not have this version');
Check::that($command > 0, 'the install command is missing');
Check::that($command < $fallback, 'the install command must come before the build fallback');
Check::that(
    preg_match('/\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io|Packagist)\b/i', $page) === 0,
    'the page says that the package is absent from a registry'
);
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
