<?php

declare(strict_types=1);

// Load the library and print the result, for loader.php.
require __DIR__ . '/bootstrap.php';

use RiceMath\Dimensional\Dimensional;
use RiceMath\Dimensional\DimensionalException;

try {
    echo 'loaded ', Dimensional::version(), "\n";
} catch (DimensionalException $e) {
    echo $e->kind->name, ': ', $e->getMessage(), "\n";
}
