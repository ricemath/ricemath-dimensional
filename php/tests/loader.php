<?php

declare(strict_types=1);

// Given a bad library path, when the package loads, then the error names each place tried.
require __DIR__ . '/bootstrap.php';

$php = PHP_BINARY;
$script = escapeshellarg(__DIR__ . '/loader_child.php');
$env = 'RICEMATH_DIMENSIONAL_LIB=' . escapeshellarg('/no/such/dir/libx.so');
$out = (string) shell_exec("env $env " . escapeshellarg($php) . " -d ffi.enable=1 $script 2>&1");
Check::that(str_contains($out, 'Loader'), "the kind is Loader: $out");
Check::that(str_contains($out, 'RICEMATH_DIMENSIONAL_LIB'), 'the message names the variable');
Check::that(str_contains($out, '/no/such/dir/libx.so'), 'the message names the path');
Check::that(str_contains($out, 'php/lib'), 'the message names php/lib');
Check::that(str_contains($out, 'system search'), 'the message names the system search');
$good = (string) getenv('RICEMATH_DIMENSIONAL_LIB');
$out = (string) shell_exec(
    'env RICEMATH_DIMENSIONAL_LIB=' . escapeshellarg($good) . ' ' . escapeshellarg($php)
    . " -d ffi.enable=1 $script 2>&1",
);
Check::that(str_contains($out, 'loaded'), "the library loads from the variable: $out");
Check::finish('loader');
