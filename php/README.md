# dimensional, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

Find combinations of measurements whose units cancel, and compute named numbers such as the Reynolds number. Use it in PHP 8.2 or later.

Source and issues: [github.com/ricemath/ricemath-dimensional/tree/main/php](https://github.com/ricemath/ricemath-dimensional/tree/main/php).

## What the library does

The library takes measurements, such as speed, pipe width and the fluid's resistance to flow. It gives you numbers whose units cancel. You can compare two flows with these numbers, for example a small test pipe and a large pipe.

The package calls the C library `ricemath_dimensional_capi` with the FFI extension of PHP. The namespace is `RiceMath\Dimensional`. The class `Dimensional` holds every function as a static method. Each function has a form for `double` and a form with the ending `F32` for `float`. A call that the library rejects throws `DimensionalException`.

## Install

The package is not on Packagist. Copy the folder `php/` of the repository to your project and build the C library from the source. The package needs the PHP extension `ffi` and no other package.

1. Build the C library from a checkout of the repository: `cargo build --release -p ricemath-dimensional-capi`. This makes `target/release/libricemath_dimensional_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Copy the folder `php/` into your project, for example to `libs/dimensional`.
3. Add a Composer path repository to the `composer.json` of your project, then require the package `ricemath/dimensional`:

```json
{
    "repositories": [{"type": "path", "url": "libs/dimensional"}],
    "require": {"ricemath/dimensional": "*"}
}
```

4. Put the C library in `libs/dimensional/lib/`, or set the environment variable `RICEMATH_DIMENSIONAL_LIB` to the full path of the library file.

The package finds the C library in this order:

1. the file named by the environment variable `RICEMATH_DIMENSIONAL_LIB`;
2. the folder `lib/` of the package;
3. the system library search.

When none works, the exception `DimensionalException` has the kind `Loader`. Its message names each place that the package tried.

### The FFI extension

The extension `ffi` must be on. The command line allows FFI when the setting `ffi.enable` is `true` or `preload`; the default is `preload`, and `preload` does not allow FFI in a command line program. Run your program with `php -d ffi.enable=1 program.php`.

A web server (PHP-FPM or Apache) allows FFI only in a preloaded file. Set `ffi.enable=preload` and `opcache.preload=/path/to/preload.php` in `php.ini`. The file `preload.php` loads the package classes, for example with `require_once` of `vendor/autoload.php` and a call of `RiceMath\Dimensional\Dimensional::version()`. The setting `ffi.enable=1` is for a program that you trust: it lets each script use FFI.

## Quick start

This program is complete. It computes one Reynolds number, shows an error, and then calls the form with a standard deviation. Save it as `example.php` next to the `vendor` folder of Composer.

<!-- example of php/README.md -->
```php
<?php

declare(strict_types=1);

use RiceMath\Dimensional\Dimensional;
use RiceMath\Dimensional\DimensionalException;
use RiceMath\Dimensional\Measured;

require __DIR__ . '/vendor/autoload.php';

ini_set('precision', '-1');

$re = Dimensional::reynolds(998.2, 1.5, 0.05, 0.001002);
echo 'Reynolds number: ', $re, "\n";
try {
    Dimensional::reynolds(-1.0, 1.5, 0.05, 0.001002);
} catch (DimensionalException $e) {
    echo 'kind: ', $e->kind->name, "\n";
    echo 'field: ', $e->field, "\n";
    echo 'reason: ', $e->reason, "\n";
}
$u = Dimensional::reynoldsU(
    Measured::exact(998.2),
    new Measured(1.5, 0.03),
    Measured::exact(0.05),
    Measured::exact(0.001002),
);
echo 'value: ', $u->value, "\n";
echo 'stdDev: ', $u->stdDev, "\n";
echo 'note: ', $u->noteText(), "\n";
```

<!-- expected output of the example of php/README.md -->
```text
Reynolds number: 74715.56886227545
kind: InvalidInput
field: rho
reason: must be finite and greater than 0
value: 74715.56886227545
stdDev: 1494.311377245509
note: none
```

## Errors

A call that the library rejects throws `DimensionalException`. The process goes on. The exception has these read-only fields:

- `kind` is a case of the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation`, `Unavailable` or `Loader`. `InvalidInput` means that an input breaks a rule. `NoValue` means that the result does not fit the number type.
- `field` names the input that broke a rule, such as `rho`.
- `parameter` is the position of the parameter in the C call, or -1.
- `reason` says in plain words what is wrong.
- `expected`, `found`, `index`, `expectedValue` and `foundValue` give more numbers. Each one is `null` when the library gives no such number.

The example above shows the error for a negative density: the kind is `InvalidInput`, the field is `rho`, and the reason is `must be finite and greater than 0`. A status code of the C library never reaches your program as a number.

## Results with a standard deviation

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/numbers-with-an-uncertainty.md) has one worked example, warnings, unavailable outputs and correlated inputs.

Plain calls do not change. Each function also has a form with the ending `U` that takes `Measured` values (a value and a standard deviation) and returns an `UncertainResult`. A function with the ending `Propagate` takes arrays of values and of standard deviations, and an optional correlation matrix. It gives the gradient in `UncertainResult::$gradient`.

`UncertainResult` has `value`, `stdDev` and `note`. Read `note` after each call. A `note` of 0 means that there is no report. The method `noteText()` gives `none`, `near_limit` or `unavailable`, and `noteInput()` gives the zero-based position of the input that the note names, or -1. A note is not an error: `value` is still the plain result. The kind `near_limit` means that the interval of two standard deviations of an input reaches the edge of its allowed range. The kind `unavailable` means that no linear uncertainty exists, so `stdDev` is not a usable number.

An input standard deviation must be finite and not negative. Use `Measured::exact()` for an input with no uncertainty.

## Functions and threads

Each call uses its own memory and keeps none after it returns. The library stores no state between calls.

## Functions that PHP does not have

- `rm_dimensional_error_kind` and `rm_dimensional_error_kind_name` turn a status code into a kind and a name. PHP has no use for them, because the package turns each status code into `DimensionalException` with the enum `kind`.
- No C function takes a callback, so no method takes a closure.

## Function table

Each line shows a function, its inputs with their units, and its result with its unit. A `double` form and its `F32` form share a line. A name with the ending `U` takes `Measured` inputs. A name with the ending `Propagate` takes arrays.

<!-- gen_php:table begin -->
| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `reynolds`, `reynoldsF32` | `rho` (kg/m³), `v` (m/s), `l` (m), `mu` (Pa s) | (unit 1) |
| `reynoldsKinematic`, `reynoldsKinematicF32` | `v` (m/s), `l` (m), `nu` (m²/s) | (unit 1) |
| `mach`, `machF32` | `v` (m/s), `c` (m/s) | (unit 1) |
| `froude`, `froudeF32` | `v` (m/s), `g` (m/s²), `l` (m) | (unit 1) |
| `euler`, `eulerF32` | `dp` (Pa), `rho` (kg/m³), `v` (m/s) | (unit 1) |
| `strouhal`, `strouhalF32` | `f` (Hz), `l` (m), `v` (m/s) | (unit 1) |
| `knudsen`, `knudsenF32` | `lambda` (m), `l` (m) | (unit 1) |
| `weber`, `weberF32` | `rho` (kg/m³), `v` (m/s), `l` (m), `sigma` (N/m) | (unit 1) |
| `capillary`, `capillaryF32` | `mu` (Pa s), `v` (m/s), `sigma` (N/m) | (unit 1) |
| `bond`, `bondF32` | `drho` (kg/m³), `g` (m/s²), `l` (m), `sigma` (N/m) | (unit 1) |
| `prandtl`, `prandtlF32` | `cp` (J/(kg K), `mu` (Pa s), `k` (W/(m K) | (unit 1) |
| `nusselt`, `nusseltF32` | `h` (W/(m² K), `l` (m), `k` (W/(m K) | (unit 1) |
| `biot`, `biotF32` | `h` (W/(m² K), `l` (m), `k` (W/(m K) | (unit 1) |
| `peclet`, `pecletF32` | `v` (m/s), `l` (m), `alpha` (m²/s) | (unit 1) |
| `stanton`, `stantonF32` | `h` (W/(m² K), `rho` (kg/m³), `v` (m/s), `cp` (J/(kg K) | (unit 1) |
| `fourier`, `fourierF32` | `alpha` (m²/s), `t` (s), `l` (m) | (unit 1) |
| `schmidt`, `schmidtF32` | `nu` (m²/s), `d` (m²/s) | (unit 1) |
| `sherwood`, `sherwoodF32` | `hm` (m/s), `l` (m), `d` (m²/s) | (unit 1) |
| `lewis`, `lewisF32` | `alpha` (m²/s), `d` (m²/s) | (unit 1) |
| `massPeclet`, `massPecletF32` | `v` (m/s), `l` (m), `d` (m²/s) | (unit 1) |
| `grashof`, `grashofF32` | `g` (m/s²), `beta` (1/K), `dt` (K), `l` (m), `nu` (m²/s) | (unit 1) |
| `rayleigh`, `rayleighF32` | `g` (m/s²), `beta` (1/K), `dt` (K), `l` (m), `nu` (m²/s), `alpha` (m²/s) | (unit 1) |
| `richardson`, `richardsonF32` | `g` (m/s²), `beta` (1/K), `dt` (K), `l` (m), `v` (m/s) | (unit 1) |
| `eckert`, `eckertF32` | `v` (m/s), `cp` (J/(kg K), `dt` (K) | (unit 1) |
| `echelonForm` | `vars`, `vars_len` | see the function section |
| `rank` | `vars` (unit 1) | (unit 1) |
| `productDimension` | `vars` (unit 1), `exponents` (unit 1) | see the function section |
| `nullspaceBasis` | `vars` (unit 1), `out` (unit 1) | see the function section |
| `defaultRepeating` | `vars` (unit 1), `out` (unit 1) | see the function section |
| `piGroups` | `vars` (unit 1), `repeating` (unit 1), `out` (unit 1) | see the function section |
| `dimensionProduct` | `a`, `b` | see the function section |
| `dimensionQuotient` | `a`, `b` | see the function section |
| `dimensionPower` | `a`, `k` | see the function section |
| `rationalNew` | `num`, `den` | see the function section |
| `rationalCheckedAdd` | `a`, `b` | see the function section |
| `rationalCheckedSub` | `a`, `b` | see the function section |
| `rationalCheckedMul` | `a`, `b` | see the function section |
| `rationalCheckedDiv` | `a`, `b` | see the function section |
| `rationalCheckedNeg` | `a` | see the function section |
| `formatDimension` | `d` (unit 1), `buf` (bytes) | see the function section |
| `parseDimension` | `text` (no physical units) | see the function section |
| `find` | `symbol` (text, no physical units) | see the function section |
| `catalog` | `index` | see the function section |
| `archimedes`, `archimedesF32` | `rho` (kg/m³), `drho` (kg/m³), `g` (m/s²), `l` (m), `mu` (Pa s) | (unit 1) |
| `galilei`, `galileiF32` | `g` (m/s²), `l` (m), `nu` (m²/s) | (unit 1) |
| `morton`, `mortonF32` | `g` (m/s²), `mu` (Pa s), `drho` (kg/m³), `rho` (kg/m³), `sigma` (N/m) | (unit 1) |
| `ohnesorge`, `ohnesorgeF32` | `mu` (Pa s), `rho` (kg/m³), `sigma` (N/m), `l` (m) | (unit 1) |
| `dean`, `deanF32` | `rho` (kg/m³), `v` (m/s), `d` (m), `mu` (Pa s), `dc` (m) | (unit 1) |
| `rossby`, `rossbyF32` | `v` (m/s), `f` (rad/s), `l` (m) | (unit 1) |
| `ekman`, `ekmanF32` | `nu` (m²/s), `f` (rad/s), `l` (m) | (unit 1) |
| `cauchy`, `cauchyF32` | `rho` (kg/m³), `v` (m/s), `k_bulk` (Pa) | (unit 1) |
| `stokesNumber`, `stokesNumberF32` | `tau` (s), `v` (m/s), `l` (m) | (unit 1) |
| `hartmann`, `hartmannF32` | `b` (T), `l` (m), `sigma_e` (S/m), `mu` (Pa s) | (unit 1) |
| `jakob`, `jakobF32` | `cp` (J/(kg K), `dt` (K), `h_fg` (J/kg) | (unit 1) |
| `stefan`, `stefanF32` | `cp` (J/(kg K), `dt` (K), `l_f` (J/kg) | (unit 1) |
| `graetz`, `graetzF32` | `v` (m/s), `d` (m), `x` (m), `alpha` (m²/s) | (unit 1) |
| `boiling`, `boilingF32` | `q` (W/m²), `mass_flux` (kg/(m² s), `h_fg` (J/kg) | (unit 1) |
| `damkohler`, `damkohlerF32` | `k` (1/s), `l` (m), `v` (m/s) | (unit 1) |
| `thieleModulus`, `thieleModulusF32` | `l` (m), `k` (1/s), `d` (m²/s) | (unit 1) |
| `massStanton`, `massStantonF32` | `hm` (m/s), `v` (m/s) | (unit 1) |
| `massBiot`, `massBiotF32` | `hm` (m/s), `l` (m), `d` (m²/s) | (unit 1) |
| `catalogLen` |  | see the function section |
| `errorKind` |  | see the function section |
| `errorKindName` |  | see the function section |
| `version` |  | see the function section |
| `repeatingByPreference` | `vars` (unit 1), `order` (unit 1), `out` (unit 1) | see the function section |
| `isRepeatingSet` | `vars` (unit 1), `repeating` (unit 1) | see the function section |
| `piValue`, `piValueF32` | `group` (unit 1), `values` (coherent units matching the group) | (unit 1 for powers that cancel the input dimensions) |
| `prototypeValue`, `prototypeValueF32` | `group` (unit 1), `model` (coherent units), `prototype` (same coherent units), `unknown` (unit 1) | see the function section |
| `reynoldsPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `reynoldsKinematicPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `machPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `froudePropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `eulerPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `strouhalPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `knudsenPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `weberPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `capillaryPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `bondPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `prandtlPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `nusseltPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `biotPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `pecletPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `stantonPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `fourierPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `schmidtPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `sherwoodPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `lewisPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `massPecletPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `grashofPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `rayleighPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `richardsonPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `eckertPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `archimedesPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `galileiPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `mortonPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `ohnesorgePropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `deanPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `rossbyPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `ekmanPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `cauchyPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `stokesNumberPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `hartmannPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `jakobPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `stefanPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `graetzPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `boilingPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `damkohlerPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `thieleModulusPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `massStantonPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `massBiotPropagate` | `value`, `std_dev`, `corr`, `out_value`, `out_std_dev`, `out_note` | `UncertainResult`: value, standard deviation, note |
| `reynoldsU`, `reynoldsF32U` | `rho`, `v`, `l`, `mu` | `UncertainResult`: value, standard deviation, note |
| `reynoldsKinematicU`, `reynoldsKinematicF32U` | `v`, `l`, `nu` | `UncertainResult`: value, standard deviation, note |
| `machU`, `machF32U` | `v`, `c` | `UncertainResult`: value, standard deviation, note |
| `froudeU`, `froudeF32U` | `v`, `g`, `l` | `UncertainResult`: value, standard deviation, note |
| `eulerU`, `eulerF32U` | `dp`, `rho`, `v` | `UncertainResult`: value, standard deviation, note |
| `strouhalU`, `strouhalF32U` | `f`, `l`, `v` | `UncertainResult`: value, standard deviation, note |
| `knudsenU`, `knudsenF32U` | `lambda`, `l` | `UncertainResult`: value, standard deviation, note |
| `weberU`, `weberF32U` | `rho`, `v`, `l`, `sigma` | `UncertainResult`: value, standard deviation, note |
| `capillaryU`, `capillaryF32U` | `mu`, `v`, `sigma` | `UncertainResult`: value, standard deviation, note |
| `bondU`, `bondF32U` | `drho`, `g`, `l`, `sigma` | `UncertainResult`: value, standard deviation, note |
| `prandtlU`, `prandtlF32U` | `cp`, `mu`, `k` | `UncertainResult`: value, standard deviation, note |
| `nusseltU`, `nusseltF32U` | `h`, `l`, `k` | `UncertainResult`: value, standard deviation, note |
| `biotU`, `biotF32U` | `h`, `l`, `k` | `UncertainResult`: value, standard deviation, note |
| `pecletU`, `pecletF32U` | `v`, `l`, `alpha` | `UncertainResult`: value, standard deviation, note |
| `stantonU`, `stantonF32U` | `h`, `rho`, `v`, `cp` | `UncertainResult`: value, standard deviation, note |
| `fourierU`, `fourierF32U` | `alpha`, `t`, `l` | `UncertainResult`: value, standard deviation, note |
| `schmidtU`, `schmidtF32U` | `nu`, `d` | `UncertainResult`: value, standard deviation, note |
| `sherwoodU`, `sherwoodF32U` | `hm`, `l`, `d` | `UncertainResult`: value, standard deviation, note |
| `lewisU`, `lewisF32U` | `alpha`, `d` | `UncertainResult`: value, standard deviation, note |
| `massPecletU`, `massPecletF32U` | `v`, `l`, `d` | `UncertainResult`: value, standard deviation, note |
| `grashofU`, `grashofF32U` | `g`, `beta`, `dt`, `l`, `nu` | `UncertainResult`: value, standard deviation, note |
| `rayleighU`, `rayleighF32U` | `g`, `beta`, `dt`, `l`, `nu`, `alpha` | `UncertainResult`: value, standard deviation, note |
| `richardsonU`, `richardsonF32U` | `g`, `beta`, `dt`, `l`, `v` | `UncertainResult`: value, standard deviation, note |
| `eckertU`, `eckertF32U` | `v`, `cp`, `dt` | `UncertainResult`: value, standard deviation, note |
| `archimedesU`, `archimedesF32U` | `rho`, `drho`, `g`, `l`, `mu` | `UncertainResult`: value, standard deviation, note |
| `galileiU`, `galileiF32U` | `g`, `l`, `nu` | `UncertainResult`: value, standard deviation, note |
| `mortonU`, `mortonF32U` | `g`, `mu`, `drho`, `rho`, `sigma` | `UncertainResult`: value, standard deviation, note |
| `ohnesorgeU`, `ohnesorgeF32U` | `mu`, `rho`, `sigma`, `l` | `UncertainResult`: value, standard deviation, note |
| `deanU`, `deanF32U` | `rho`, `v`, `d`, `mu`, `dc` | `UncertainResult`: value, standard deviation, note |
| `rossbyU`, `rossbyF32U` | `v`, `f`, `l` | `UncertainResult`: value, standard deviation, note |
| `ekmanU`, `ekmanF32U` | `nu`, `f`, `l` | `UncertainResult`: value, standard deviation, note |
| `cauchyU`, `cauchyF32U` | `rho`, `v`, `k_bulk` | `UncertainResult`: value, standard deviation, note |
| `stokesNumberU`, `stokesNumberF32U` | `tau`, `v`, `l` | `UncertainResult`: value, standard deviation, note |
| `hartmannU`, `hartmannF32U` | `b`, `l`, `sigma_e`, `mu` | `UncertainResult`: value, standard deviation, note |
| `jakobU`, `jakobF32U` | `cp`, `dt`, `h_fg` | `UncertainResult`: value, standard deviation, note |
| `stefanU`, `stefanF32U` | `cp`, `dt`, `l_f` | `UncertainResult`: value, standard deviation, note |
| `graetzU`, `graetzF32U` | `v`, `d`, `x`, `alpha` | `UncertainResult`: value, standard deviation, note |
| `boilingU`, `boilingF32U` | `q`, `mass_flux`, `h_fg` | `UncertainResult`: value, standard deviation, note |
| `damkohlerU`, `damkohlerF32U` | `k`, `l`, `v` | `UncertainResult`: value, standard deviation, note |
| `thieleModulusU`, `thieleModulusF32U` | `l`, `k`, `d` | `UncertainResult`: value, standard deviation, note |
| `massStantonU`, `massStantonF32U` | `hm`, `v` | `UncertainResult`: value, standard deviation, note |
| `massBiotU`, `massBiotF32U` | `hm`, `l`, `d` | `UncertainResult`: value, standard deviation, note |
<!-- gen_php:table end -->

## Functions

<!-- gen_php:sections begin -->
### reynolds

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

**PHP call:** `Dimensional::reynolds(float $rho, float $v, float $l, float $mu): float`

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The reynolds value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### reynoldsKinematic

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

**PHP call:** `Dimensional::reynoldsKinematic(float $v, float $l, float $nu): float`

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The reynolds kinematic value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### mach

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

**PHP call:** `Dimensional::mach(float $v, float $c): float`

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `c` (m/s): speed of sound; finite, greater than 0.

**Result:** The mach value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### froude

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

**PHP call:** `Dimensional::froude(float $v, float $g, float $l): float`

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The froude value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### euler

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

**PHP call:** `Dimensional::euler(float $dp, float $rho, float $v): float`

**Inputs:**

- `dp` (Pa): signed pressure difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The euler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### strouhal

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

**PHP call:** `Dimensional::strouhal(float $f, float $l, float $v): float`

**Inputs:**

- `f` (Hz): frequency; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The strouhal value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### knudsen

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

**PHP call:** `Dimensional::knudsen(float $lambda, float $l): float`

**Inputs:**

- `lambda` (m): mean distance between molecular collisions; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The knudsen value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### weber

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

**PHP call:** `Dimensional::weber(float $rho, float $v, float $l, float $sigma): float`

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The weber value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### capillary

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

**PHP call:** `Dimensional::capillary(float $mu, float $v, float $sigma): float`

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The capillary value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### bond

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

**PHP call:** `Dimensional::bond(float $drho, float $g, float $l, float $sigma): float`

**Inputs:**

- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The bond value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### prandtl

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

**PHP call:** `Dimensional::prandtl(float $cp, float $mu, float $k): float`

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity; finite, greater than 0.

**Result:** The prandtl value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### nusselt

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

**PHP call:** `Dimensional::nusselt(float $h, float $l, float $k): float`

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the fluid; finite, greater than 0.

**Result:** The nusselt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### biot

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

**PHP call:** `Dimensional::biot(float $h, float $l, float $k): float`

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the solid; finite, greater than 0.

**Result:** The biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### peclet

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

**PHP call:** `Dimensional::peclet(float $v, float $l, float $alpha): float`

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### stanton

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

**PHP call:** `Dimensional::stanton(float $h, float $rho, float $v, float $cp): float`

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.

**Result:** The stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### fourier

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

**PHP call:** `Dimensional::fourier(float $alpha, float $t, float $l): float`

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `t` (s): elapsed time; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The fourier value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### schmidt

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

**PHP call:** `Dimensional::schmidt(float $nu, float $d): float`

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The schmidt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### sherwood

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

**PHP call:** `Dimensional::sherwood(float $hm, float $l, float $d): float`

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The sherwood value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### lewis

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

**PHP call:** `Dimensional::lewis(float $alpha, float $d): float`

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The lewis value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### massPeclet

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

**PHP call:** `Dimensional::massPeclet(float $v, float $l, float $d): float`

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The mass peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### grashof

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

**PHP call:** `Dimensional::grashof(float $g, float $beta, float $dt, float $l, float $nu): float`

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The grashof value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### rayleigh

**In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

**PHP call:** `Dimensional::rayleigh(float $g, float $beta, float $dt, float $l, float $nu, float $alpha): float`

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The rayleigh value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### richardson

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

**PHP call:** `Dimensional::richardson(float $g, float $beta, float $dt, float $l, float $v): float`

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The richardson value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### eckert

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

**PHP call:** `Dimensional::eckert(float $v, float $cp, float $dt): float`

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign, but not 0.

**Result:** The eckert value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### rank

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.

**Result:** The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.

**It fails when:** The variable list breaks its listed limits.

### productDimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `exponents` (unit 1): one `i64` power for each variable; every `i64` value is allowed.

**Result:** The dimension of the product.

**It fails when:** The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`.

### nullspaceBasis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): output rows of 16 `i64` entries; at least variable count minus rank rows.

**Result:** The number of rows written; each row holds integer powers, with unused entries zero and later rows unchanged.

**It fails when:** The variables are invalid, output space is short, or an exact result exceeds its integer range.

### defaultRepeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; the first independent variable indices, in input order; later entries are unchanged.

**It fails when:** The variables are invalid or output space is short.

### piGroups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): rank distinct valid variable indices; their dimensions must be independent.
- `out` (unit 1): rows of 16 rational powers; at least variable count minus rank rows.

**Result:** The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and later rows unchanged.

**It fails when:** The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range.

### formatDimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

**Inputs:**

- `d` (unit 1): any dimension with `i32` exponents.
- `buf` (bytes): a writable buffer large enough for the complete UTF-8 text.

**Result:** Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.

**It fails when:** The buffer is too short.

### parseDimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

**Inputs:**

- `text` (no physical units): `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^`; `Theta` also means `Θ`; separators are spaces, `*` or `·`.

**Result:** The parsed dimension; repeated symbols have their powers added.

**It fails when:** The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`.

### find

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

**Inputs:**

- `symbol` (text, no physical units): an exact catalog symbol such as `Re`; case and spaces matter.

**Result:** A borrowed definition with its name, calculation function and factors.

**It fails when:** The symbol is not in the catalog.

### catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

**Inputs:**

- None.

**Result:** A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms.

**It fails when:** Never.

### archimedes

**In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

**PHP call:** `Dimensional::archimedes(float $rho, float $drho, float $g, float $l, float $mu): float`

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The archimedes value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### galilei

**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

**PHP call:** `Dimensional::galilei(float $g, float $l, float $nu): float`

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The galilei value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### morton

**In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

**PHP call:** `Dimensional::morton(float $g, float $mu, float $drho, float $rho, float $sigma): float`

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The morton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### ohnesorge

**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

**PHP call:** `Dimensional::ohnesorge(float $mu, float $rho, float $sigma, float $l): float`

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ohnesorge value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### dean

**In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

**PHP call:** `Dimensional::dean(float $rho, float $v, float $d, float $mu, float $dc): float`

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `dc` (m): coil diameter; finite, greater than 0.

**Result:** The dean value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### rossby

**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

**PHP call:** `Dimensional::rossby(float $v, float $f, float $l): float`

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The rossby value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### ekman

**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

**PHP call:** `Dimensional::ekman(float $nu, float $f, float $l): float`

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ekman value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### cauchy

**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

**PHP call:** `Dimensional::cauchy(float $rho, float $v, float $kBulk): float`

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `k_bulk` (Pa): bulk modulus; finite, greater than 0.

**Result:** The cauchy value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### stokesNumber

**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

**PHP call:** `Dimensional::stokesNumber(float $tau, float $v, float $l): float`

**Inputs:**

- `tau` (s): particle relaxation time; finite, 0 or greater.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The stokes number value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### hartmann

**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

**PHP call:** `Dimensional::hartmann(float $b, float $l, float $sigmaE, float $mu): float`

**Inputs:**

- `b` (T): magnetic flux density; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma_e` (S/m): electrical conductivity; finite, 0 or greater.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The hartmann value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### jakob

**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

**PHP call:** `Dimensional::jakob(float $cp, float $dt, float $hFg): float`

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): wall temperature minus saturation temperature; finite, any sign.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The jakob value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### stefan

**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

**PHP call:** `Dimensional::stefan(float $cp, float $dt, float $lF): float`

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign.
- `l_f` (J/kg): latent heat of melting; finite, greater than 0.

**Result:** The stefan value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### graetz

**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

**PHP call:** `Dimensional::graetz(float $v, float $d, float $x, float $alpha): float`

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `x` (m): distance from the entrance; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The graetz value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### boiling

**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

**PHP call:** `Dimensional::boiling(float $q, float $massFlux, float $hFg): float`

**Inputs:**

- `q` (W/m²): heat flux at the surface; finite, 0 or greater.
- `mass_flux` (kg/(m² s)): mass flow per area; finite, greater than 0.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The boiling value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### damkohler

**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

**PHP call:** `Dimensional::damkohler(float $k, float $l, float $v): float`

**Inputs:**

- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The damkohler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### thieleModulus

**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

**PHP call:** `Dimensional::thieleModulus(float $l, float $k, float $d): float`

**Inputs:**

- `l` (m): characteristic length; finite, 0 or greater.
- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `d` (m²/s): effective diffusivity inside the material; finite, greater than 0.

**Result:** The thiele modulus value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### massStanton

**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

**PHP call:** `Dimensional::massStanton(float $hm, float $v): float`

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The mass stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### massBiot

**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

**PHP call:** `Dimensional::massBiot(float $hm, float $l, float $d): float`

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): diffusivity inside the solid; finite, greater than 0.

**Result:** The mass biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

### repeatingByPreference

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `order` (unit 1): every variable index exactly once, in preference order.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; independent variable indices in preference order, with later entries unchanged.

**It fails when:** The variables are invalid, order is not a permutation, or output space is short.

### isRepeatingSet

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): distinct indices, each less than the variable count.

**Result:** True for an independent set of rank variables; false for dependent sets or a wrong count.

**It fails when:** The variables are invalid or an index is repeated or outside the variable list.

### piValue

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

**Inputs:**

- `group` (unit 1): 1 to 16 rational powers; reduced denominators 1 or 2, with powers from -16 to 16.
- `values` (coherent units matching the group): one finite, positive value for each power.

**Result:** The group value (unit 1 for powers that cancel the input dimensions).

**It fails when:** The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows.

### prototypeValue

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

**Inputs:**

- `group` (unit 1): 1 to 16 rational powers; reduced denominators 1 or 2, with powers from -16 to 16.
- `model` (coherent units): one finite, positive measurement per power.
- `prototype` (same coherent units): one finite, positive measurement per power, including a positive placeholder at the unknown position.
- `unknown` (unit 1): a valid group index whose power is 1 or -1.

**Result:** The unknown prototype measurement, in the same unit as that model entry.

**It fails when:** The group, model, prototype or unknown breaks its listed rules, or the result overflows.

### reynoldsPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds number.

**PHP call:** `Dimensional::reynoldsPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### reynoldsKinematicPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds kinematic number.

**PHP call:** `Dimensional::reynoldsKinematicPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### machPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mach number.

**PHP call:** `Dimensional::machPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, c. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### froudePropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the froude number.

**PHP call:** `Dimensional::froudePropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, g, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### eulerPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the euler number.

**PHP call:** `Dimensional::eulerPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### strouhalPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the strouhal number.

**PHP call:** `Dimensional::strouhalPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: f, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### knudsenPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the knudsen number.

**PHP call:** `Dimensional::knudsenPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: lambda, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### weberPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the weber number.

**PHP call:** `Dimensional::weberPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### capillaryPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the capillary number.

**PHP call:** `Dimensional::capillaryPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, v, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### bondPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the bond number.

**PHP call:** `Dimensional::bondPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### prandtlPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the prandtl number.

**PHP call:** `Dimensional::prandtlPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, mu, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### nusseltPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the nusselt number.

**PHP call:** `Dimensional::nusseltPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### biotPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the biot number.

**PHP call:** `Dimensional::biotPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### pecletPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the peclet number.

**PHP call:** `Dimensional::pecletPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### stantonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stanton number.

**PHP call:** `Dimensional::stantonPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, rho, v, cp. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### fourierPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the fourier number.

**PHP call:** `Dimensional::fourierPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, t, l. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### schmidtPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the schmidt number.

**PHP call:** `Dimensional::schmidtPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### sherwoodPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the sherwood number.

**PHP call:** `Dimensional::sherwoodPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### lewisPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the lewis number.

**PHP call:** `Dimensional::lewisPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### massPecletPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass peclet number.

**PHP call:** `Dimensional::massPecletPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### grashofPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the grashof number.

**PHP call:** `Dimensional::grashofPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### rayleighPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rayleigh number.

**PHP call:** `Dimensional::rayleighPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 6 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### richardsonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the richardson number.

**PHP call:** `Dimensional::richardsonPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### eckertPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the eckert number.

**PHP call:** `Dimensional::eckertPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, cp. Smooth zero crossings of signed inputs need no warning. Eckert is unavailable when the two-sigma interval for dt reaches zero.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### archimedesPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the archimedes number.

**PHP call:** `Dimensional::archimedesPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, g, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### galileiPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the galilei number.

**PHP call:** `Dimensional::galileiPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### mortonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the morton number.

**PHP call:** `Dimensional::mortonPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, mu, rho, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### ohnesorgePropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ohnesorge number.

**PHP call:** `Dimensional::ohnesorgePropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, rho, sigma, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### deanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the dean number.

**PHP call:** `Dimensional::deanPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, d, mu, dc. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### rossbyPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rossby number.

**PHP call:** `Dimensional::rossbyPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### ekmanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ekman number.

**PHP call:** `Dimensional::ekmanPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### cauchyPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the cauchy number.

**PHP call:** `Dimensional::cauchyPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, k_bulk. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### stokesNumberPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stokes number number.

**PHP call:** `Dimensional::stokesNumberPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: tau, v, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### hartmannPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the hartmann number.

**PHP call:** `Dimensional::hartmannPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: b, l, sigma_e, mu. Smooth zero crossings of signed inputs need no warning. It is unavailable when sigma_e is 0 and has a deviation: the slope is vertical there. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### jakobPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the jakob number.

**PHP call:** `Dimensional::jakobPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, h_fg. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### stefanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stefan number.

**PHP call:** `Dimensional::stefanPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, l_f. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### graetzPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the graetz number.

**PHP call:** `Dimensional::graetzPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, d, x, alpha. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### boilingPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the boiling number.

**PHP call:** `Dimensional::boilingPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: q, mass_flux, h_fg. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### damkohlerPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the damkohler number.

**PHP call:** `Dimensional::damkohlerPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: k, l, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### thieleModulusPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the thiele modulus number.

**PHP call:** `Dimensional::thieleModulusPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: l, k, d. At k = 0 the slope is infinite: the output is unavailable when k has a standard deviation above 0, and the reason names k. There are no formula jumps in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### massStantonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass stanton number.

**PHP call:** `Dimensional::massStantonPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### massBiotPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass biot number.

**PHP call:** `Dimensional::massBiotPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

### reynoldsU

**In plain words:** Calculates the reynolds number with input standard deviations.

**PHP call:** `Dimensional::reynoldsU(Measured $rho, Measured $v, Measured $l, Measured $mu): UncertainResult`

**Inputs:** Measured inputs rho, v, l, mu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### reynoldsKinematicU

**In plain words:** Calculates the reynolds kinematic number with input standard deviations.

**PHP call:** `Dimensional::reynoldsKinematicU(Measured $v, Measured $l, Measured $nu): UncertainResult`

**Inputs:** Measured inputs v, l, nu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### machU

**In plain words:** Calculates the mach number with input standard deviations.

**PHP call:** `Dimensional::machU(Measured $v, Measured $c): UncertainResult`

**Inputs:** Measured inputs v, c in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, c. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### froudeU

**In plain words:** Calculates the froude number with input standard deviations.

**PHP call:** `Dimensional::froudeU(Measured $v, Measured $g, Measured $l): UncertainResult`

**Inputs:** Measured inputs v, g, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, g, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### eulerU

**In plain words:** Calculates the euler number with input standard deviations.

**PHP call:** `Dimensional::eulerU(Measured $dp, Measured $rho, Measured $v): UncertainResult`

**Inputs:** Measured inputs dp, rho, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### strouhalU

**In plain words:** Calculates the strouhal number with input standard deviations.

**PHP call:** `Dimensional::strouhalU(Measured $f, Measured $l, Measured $v): UncertainResult`

**Inputs:** Measured inputs f, l, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: f, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### knudsenU

**In plain words:** Calculates the knudsen number with input standard deviations.

**PHP call:** `Dimensional::knudsenU(Measured $lambda, Measured $l): UncertainResult`

**Inputs:** Measured inputs lambda, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: lambda, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### weberU

**In plain words:** Calculates the weber number with input standard deviations.

**PHP call:** `Dimensional::weberU(Measured $rho, Measured $v, Measured $l, Measured $sigma): UncertainResult`

**Inputs:** Measured inputs rho, v, l, sigma in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### capillaryU

**In plain words:** Calculates the capillary number with input standard deviations.

**PHP call:** `Dimensional::capillaryU(Measured $mu, Measured $v, Measured $sigma): UncertainResult`

**Inputs:** Measured inputs mu, v, sigma in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, v, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### bondU

**In plain words:** Calculates the bond number with input standard deviations.

**PHP call:** `Dimensional::bondU(Measured $drho, Measured $g, Measured $l, Measured $sigma): UncertainResult`

**Inputs:** Measured inputs drho, g, l, sigma in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### prandtlU

**In plain words:** Calculates the prandtl number with input standard deviations.

**PHP call:** `Dimensional::prandtlU(Measured $cp, Measured $mu, Measured $k): UncertainResult`

**Inputs:** Measured inputs cp, mu, k in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, mu, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### nusseltU

**In plain words:** Calculates the nusselt number with input standard deviations.

**PHP call:** `Dimensional::nusseltU(Measured $h, Measured $l, Measured $k): UncertainResult`

**Inputs:** Measured inputs h, l, k in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### biotU

**In plain words:** Calculates the biot number with input standard deviations.

**PHP call:** `Dimensional::biotU(Measured $h, Measured $l, Measured $k): UncertainResult`

**Inputs:** Measured inputs h, l, k in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### pecletU

**In plain words:** Calculates the peclet number with input standard deviations.

**PHP call:** `Dimensional::pecletU(Measured $v, Measured $l, Measured $alpha): UncertainResult`

**Inputs:** Measured inputs v, l, alpha in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### stantonU

**In plain words:** Calculates the stanton number with input standard deviations.

**PHP call:** `Dimensional::stantonU(Measured $h, Measured $rho, Measured $v, Measured $cp): UncertainResult`

**Inputs:** Measured inputs h, rho, v, cp in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, rho, v, cp. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### fourierU

**In plain words:** Calculates the fourier number with input standard deviations.

**PHP call:** `Dimensional::fourierU(Measured $alpha, Measured $t, Measured $l): UncertainResult`

**Inputs:** Measured inputs alpha, t, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, t, l. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### schmidtU

**In plain words:** Calculates the schmidt number with input standard deviations.

**PHP call:** `Dimensional::schmidtU(Measured $nu, Measured $d): UncertainResult`

**Inputs:** Measured inputs nu, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### sherwoodU

**In plain words:** Calculates the sherwood number with input standard deviations.

**PHP call:** `Dimensional::sherwoodU(Measured $hm, Measured $l, Measured $d): UncertainResult`

**Inputs:** Measured inputs hm, l, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### lewisU

**In plain words:** Calculates the lewis number with input standard deviations.

**PHP call:** `Dimensional::lewisU(Measured $alpha, Measured $d): UncertainResult`

**Inputs:** Measured inputs alpha, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### massPecletU

**In plain words:** Calculates the mass peclet number with input standard deviations.

**PHP call:** `Dimensional::massPecletU(Measured $v, Measured $l, Measured $d): UncertainResult`

**Inputs:** Measured inputs v, l, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### grashofU

**In plain words:** Calculates the grashof number with input standard deviations.

**PHP call:** `Dimensional::grashofU(Measured $g, Measured $beta, Measured $dt, Measured $l, Measured $nu): UncertainResult`

**Inputs:** Measured inputs g, beta, dt, l, nu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### rayleighU

**In plain words:** Calculates the rayleigh number with input standard deviations.

**PHP call:** `Dimensional::rayleighU(Measured $g, Measured $beta, Measured $dt, Measured $l, Measured $nu, Measured $alpha): UncertainResult`

**Inputs:** Measured inputs g, beta, dt, l, nu, alpha in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### richardsonU

**In plain words:** Calculates the richardson number with input standard deviations.

**PHP call:** `Dimensional::richardsonU(Measured $g, Measured $beta, Measured $dt, Measured $l, Measured $v): UncertainResult`

**Inputs:** Measured inputs g, beta, dt, l, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### eckertU

**In plain words:** Calculates the eckert number with input standard deviations.

**PHP call:** `Dimensional::eckertU(Measured $v, Measured $cp, Measured $dt): UncertainResult`

**Inputs:** Measured inputs v, cp, dt in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, cp. Smooth zero crossings of signed inputs need no warning. Eckert is unavailable when the two-sigma interval for dt reaches zero.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### archimedesU

**In plain words:** Calculates the archimedes number with input standard deviations.

**PHP call:** `Dimensional::archimedesU(Measured $rho, Measured $drho, Measured $g, Measured $l, Measured $mu): UncertainResult`

**Inputs:** Measured inputs rho, drho, g, l, mu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, g, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### galileiU

**In plain words:** Calculates the galilei number with input standard deviations.

**PHP call:** `Dimensional::galileiU(Measured $g, Measured $l, Measured $nu): UncertainResult`

**Inputs:** Measured inputs g, l, nu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### mortonU

**In plain words:** Calculates the morton number with input standard deviations.

**PHP call:** `Dimensional::mortonU(Measured $g, Measured $mu, Measured $drho, Measured $rho, Measured $sigma): UncertainResult`

**Inputs:** Measured inputs g, mu, drho, rho, sigma in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, mu, rho, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### ohnesorgeU

**In plain words:** Calculates the ohnesorge number with input standard deviations.

**PHP call:** `Dimensional::ohnesorgeU(Measured $mu, Measured $rho, Measured $sigma, Measured $l): UncertainResult`

**Inputs:** Measured inputs mu, rho, sigma, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, rho, sigma, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### deanU

**In plain words:** Calculates the dean number with input standard deviations.

**PHP call:** `Dimensional::deanU(Measured $rho, Measured $v, Measured $d, Measured $mu, Measured $dc): UncertainResult`

**Inputs:** Measured inputs rho, v, d, mu, dc in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, d, mu, dc. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### rossbyU

**In plain words:** Calculates the rossby number with input standard deviations.

**PHP call:** `Dimensional::rossbyU(Measured $v, Measured $f, Measured $l): UncertainResult`

**Inputs:** Measured inputs v, f, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### ekmanU

**In plain words:** Calculates the ekman number with input standard deviations.

**PHP call:** `Dimensional::ekmanU(Measured $nu, Measured $f, Measured $l): UncertainResult`

**Inputs:** Measured inputs nu, f, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### cauchyU

**In plain words:** Calculates the cauchy number with input standard deviations.

**PHP call:** `Dimensional::cauchyU(Measured $rho, Measured $v, Measured $kBulk): UncertainResult`

**Inputs:** Measured inputs rho, v, k_bulk in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, k_bulk. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### stokesNumberU

**In plain words:** Calculates the stokes number number with input standard deviations.

**PHP call:** `Dimensional::stokesNumberU(Measured $tau, Measured $v, Measured $l): UncertainResult`

**Inputs:** Measured inputs tau, v, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: tau, v, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### hartmannU

**In plain words:** Calculates the hartmann number with input standard deviations.

**PHP call:** `Dimensional::hartmannU(Measured $b, Measured $l, Measured $sigmaE, Measured $mu): UncertainResult`

**Inputs:** Measured inputs b, l, sigma_e, mu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: b, l, sigma_e, mu. Smooth zero crossings of signed inputs need no warning. It is unavailable when sigma_e is 0 and has a deviation: the slope is vertical there. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### jakobU

**In plain words:** Calculates the jakob number with input standard deviations.

**PHP call:** `Dimensional::jakobU(Measured $cp, Measured $dt, Measured $hFg): UncertainResult`

**Inputs:** Measured inputs cp, dt, h_fg in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, h_fg. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### stefanU

**In plain words:** Calculates the stefan number with input standard deviations.

**PHP call:** `Dimensional::stefanU(Measured $cp, Measured $dt, Measured $lF): UncertainResult`

**Inputs:** Measured inputs cp, dt, l_f in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, l_f. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### graetzU

**In plain words:** Calculates the graetz number with input standard deviations.

**PHP call:** `Dimensional::graetzU(Measured $v, Measured $d, Measured $x, Measured $alpha): UncertainResult`

**Inputs:** Measured inputs v, d, x, alpha in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, d, x, alpha. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### boilingU

**In plain words:** Calculates the boiling number with input standard deviations.

**PHP call:** `Dimensional::boilingU(Measured $q, Measured $massFlux, Measured $hFg): UncertainResult`

**Inputs:** Measured inputs q, mass_flux, h_fg in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: q, mass_flux, h_fg. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### damkohlerU

**In plain words:** Calculates the damkohler number with input standard deviations.

**PHP call:** `Dimensional::damkohlerU(Measured $k, Measured $l, Measured $v): UncertainResult`

**Inputs:** Measured inputs k, l, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: k, l, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### thieleModulusU

**In plain words:** Calculates the thiele modulus number with input standard deviations.

**PHP call:** `Dimensional::thieleModulusU(Measured $l, Measured $k, Measured $d): UncertainResult`

**Inputs:** Measured inputs l, k, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: l, k, d. At k = 0 the slope is infinite: the output is unavailable when k has a standard deviation above 0, and the reason names k. There are no formula jumps in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### massStantonU

**In plain words:** Calculates the mass stanton number with input standard deviations.

**PHP call:** `Dimensional::massStantonU(Measured $hm, Measured $v): UncertainResult`

**Inputs:** Measured inputs hm, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

### massBiotU

**In plain words:** Calculates the mass biot number with input standard deviations.

**PHP call:** `Dimensional::massBiotU(Measured $hm, Measured $l, Measured $d): UncertainResult`

**Inputs:** Measured inputs hm, l, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.
<!-- gen_php:sections end -->

## Release notes

- 0.1.2: first release of the PHP package. It has a method for every function of the C library, except the two that are named above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
