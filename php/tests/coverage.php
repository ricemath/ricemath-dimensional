<?php

declare(strict_types=1);

// Given the C headers, when the wrapper is read, then each function has a call or a reason.
require __DIR__ . '/bootstrap.php';

use RiceMath\Dimensional\Dimensional;

$functions = Headers::functions();
Check::that($functions !== [], 'the headers have no function');
$left = Headers::left();
$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= (string) file_get_contents($file);
}
foreach ($functions as $function) {
    if (isset($left[$function])) {
        Check::that(trim($left[$function]) !== '', "$function has an empty reason");
        Check::that(
            preg_match('/' . $function . "['(]/", $source) !== 1,
            "$function is in not-in-this-package.tsv but the wrapper calls it",
        );
        continue;
    }
    $called = preg_match('/' . $function . "['(]/", $source) === 1;
    Check::that($called, "no PHP call and no line in not-in-this-package.tsv: $function");
    Check::that(
        method_exists(Dimensional::class, Headers::method($function)),
        "no method " . Headers::method($function) . " for $function",
    );
}
foreach (array_keys($left) as $function) {
    Check::that(in_array($function, $functions, true), "$function in the tsv is not in the headers");
}
Check::finish('coverage (' . count($functions) . ' functions, ' . count($left) . ' left out)');
