# dimensional, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

Find combinations of measurements whose units cancel, and compute named numbers such as the Reynolds number. Use it in PHP 8.2 or later.

Source and issues: [github.com/ricemath/ricemath-dimensional/tree/main/php](https://github.com/ricemath/ricemath-dimensional/tree/main/php).

## What the library does

The library takes measurements, such as speed, pipe width and the fluid's resistance to flow. It gives you numbers whose units cancel. You can compare two flows with these numbers, for example a small test pipe and a large pipe.

The package calls the C library `ricemath_dimensional_capi` with the FFI extension of PHP. The namespace is `RiceMath\Dimensional`. The class `Dimensional` holds every function as a static method. Each function has a form for `double` and a form with the ending `F32` for `float`. A call that the library rejects throws `DimensionalException`.

## Install

```sh
composer require ricemath/dimensional
```

If the registry does not have this version, build it from the source. The package needs the PHP extension `ffi` and no other package.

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
| `grashofRatio` | `g`, `beta`, `dt`, `l`, `nu` | see the function section |
| `grashofI64` | `g`, `beta`, `dt`, `l`, `nu` | see the function section |
| `rayleighRatio` | `g`, `beta`, `dt`, `l`, `nu`, `alpha` | see the function section |
| `rayleighI64` | `g`, `beta`, `dt`, `l`, `nu`, `alpha` | see the function section |
| `richardsonRatio` | `g`, `beta`, `dt`, `l`, `v` | see the function section |
| `richardsonI64` | `g`, `beta`, `dt`, `l`, `v` | see the function section |
| `eckertRatio` | `v`, `cp`, `dt` | see the function section |
| `eckertI64` | `v`, `cp`, `dt` | see the function section |
| `reynoldsRatio` | `rho`, `v`, `l`, `mu` | see the function section |
| `reynoldsI64` | `rho`, `v`, `l`, `mu` | see the function section |
| `reynoldsKinematicRatio` | `v`, `l`, `nu` | see the function section |
| `reynoldsKinematicI64` | `v`, `l`, `nu` | see the function section |
| `machRatio` | `v`, `c` | see the function section |
| `machI64` | `v`, `c` | see the function section |
| `froudeRatio` | `v`, `g`, `l` | see the function section |
| `froudeI64` | `v`, `g`, `l` | see the function section |
| `eulerRatio` | `dp`, `rho`, `v` | see the function section |
| `eulerI64` | `dp`, `rho`, `v` | see the function section |
| `strouhalRatio` | `f`, `l`, `v` | see the function section |
| `strouhalI64` | `f`, `l`, `v` | see the function section |
| `weberRatio` | `rho`, `v`, `l`, `sigma` | see the function section |
| `weberI64` | `rho`, `v`, `l`, `sigma` | see the function section |
| `capillaryRatio` | `mu`, `v`, `sigma` | see the function section |
| `capillaryI64` | `mu`, `v`, `sigma` | see the function section |
| `bondRatio` | `drho`, `g`, `l`, `sigma` | see the function section |
| `bondI64` | `drho`, `g`, `l`, `sigma` | see the function section |
| `archimedesRatio` | `rho`, `drho`, `g`, `l`, `mu` | see the function section |
| `archimedesI64` | `rho`, `drho`, `g`, `l`, `mu` | see the function section |
| `galileiRatio` | `g`, `l`, `nu` | see the function section |
| `galileiI64` | `g`, `l`, `nu` | see the function section |
| `mortonRatio` | `g`, `mu`, `drho`, `rho`, `sigma` | see the function section |
| `mortonI64` | `g`, `mu`, `drho`, `rho`, `sigma` | see the function section |
| `ohnesorgeRatio` | `mu`, `rho`, `sigma`, `l` | see the function section |
| `ohnesorgeI64` | `mu`, `rho`, `sigma`, `l` | see the function section |
| `deanRatio` | `rho`, `v`, `d`, `mu`, `dc` | see the function section |
| `deanI64` | `rho`, `v`, `d`, `mu`, `dc` | see the function section |
| `rossbyRatio` | `v`, `f`, `l` | see the function section |
| `rossbyI64` | `v`, `f`, `l` | see the function section |
| `ekmanRatio` | `nu`, `f`, `l` | see the function section |
| `ekmanI64` | `nu`, `f`, `l` | see the function section |
| `cauchyRatio` | `rho`, `v`, `k_bulk` | see the function section |
| `cauchyI64` | `rho`, `v`, `k_bulk` | see the function section |
| `stokesNumberRatio` | `tau`, `v`, `l` | see the function section |
| `stokesNumberI64` | `tau`, `v`, `l` | see the function section |
| `hartmannRatio` | `b`, `l`, `sigma_e`, `mu` | see the function section |
| `hartmannI64` | `b`, `l`, `sigma_e`, `mu` | see the function section |
| `prandtlRatio` | `cp`, `mu`, `k` | see the function section |
| `prandtlI64` | `cp`, `mu`, `k` | see the function section |
| `nusseltRatio` | `h`, `l`, `k` | see the function section |
| `nusseltI64` | `h`, `l`, `k` | see the function section |
| `biotRatio` | `h`, `l`, `k` | see the function section |
| `biotI64` | `h`, `l`, `k` | see the function section |
| `pecletRatio` | `v`, `l`, `alpha` | see the function section |
| `pecletI64` | `v`, `l`, `alpha` | see the function section |
| `stantonRatio` | `h`, `rho`, `v`, `cp` | see the function section |
| `stantonI64` | `h`, `rho`, `v`, `cp` | see the function section |
| `fourierRatio` | `alpha`, `t`, `l` | see the function section |
| `fourierI64` | `alpha`, `t`, `l` | see the function section |
| `jakobRatio` | `cp`, `dt`, `h_fg` | see the function section |
| `jakobI64` | `cp`, `dt`, `h_fg` | see the function section |
| `stefanRatio` | `cp`, `dt`, `l_f` | see the function section |
| `stefanI64` | `cp`, `dt`, `l_f` | see the function section |
| `graetzRatio` | `v`, `d`, `x`, `alpha` | see the function section |
| `graetzI64` | `v`, `d`, `x`, `alpha` | see the function section |
| `boilingRatio` | `q`, `mass_flux`, `h_fg` | see the function section |
| `boilingI64` | `q`, `mass_flux`, `h_fg` | see the function section |
| `schmidtRatio` | `nu`, `d` | see the function section |
| `schmidtI64` | `nu`, `d` | see the function section |
| `sherwoodRatio` | `hm`, `l`, `d` | see the function section |
| `sherwoodI64` | `hm`, `l`, `d` | see the function section |
| `lewisRatio` | `alpha`, `d` | see the function section |
| `lewisI64` | `alpha`, `d` | see the function section |
| `massPecletRatio` | `v`, `l`, `d` | see the function section |
| `massPecletI64` | `v`, `l`, `d` | see the function section |
| `damkohlerRatio` | `k`, `l`, `v` | see the function section |
| `damkohlerI64` | `k`, `l`, `v` | see the function section |
| `thieleModulusRatio` | `l`, `k`, `d` | see the function section |
| `thieleModulusI64` | `l`, `k`, `d` | see the function section |
| `massStantonRatio` | `hm`, `v` | see the function section |
| `massStantonI64` | `hm`, `v` | see the function section |
| `massBiotRatio` | `hm`, `l`, `d` | see the function section |
| `massBiotI64` | `hm`, `l`, `d` | see the function section |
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

### reynoldsKinematic

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

**PHP call:** `Dimensional::reynoldsKinematic(float $v, float $l, float $nu): float`

### mach

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

**PHP call:** `Dimensional::mach(float $v, float $c): float`

### froude

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

**PHP call:** `Dimensional::froude(float $v, float $g, float $l): float`

### euler

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

**PHP call:** `Dimensional::euler(float $dp, float $rho, float $v): float`

### strouhal

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

**PHP call:** `Dimensional::strouhal(float $f, float $l, float $v): float`

### knudsen

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

**PHP call:** `Dimensional::knudsen(float $lambda, float $l): float`

### weber

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

**PHP call:** `Dimensional::weber(float $rho, float $v, float $l, float $sigma): float`

### capillary

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

**PHP call:** `Dimensional::capillary(float $mu, float $v, float $sigma): float`

### bond

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

**PHP call:** `Dimensional::bond(float $drho, float $g, float $l, float $sigma): float`

### prandtl

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

**PHP call:** `Dimensional::prandtl(float $cp, float $mu, float $k): float`

### nusselt

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

**PHP call:** `Dimensional::nusselt(float $h, float $l, float $k): float`

### biot

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

**PHP call:** `Dimensional::biot(float $h, float $l, float $k): float`

### peclet

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

**PHP call:** `Dimensional::peclet(float $v, float $l, float $alpha): float`

### stanton

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

**PHP call:** `Dimensional::stanton(float $h, float $rho, float $v, float $cp): float`

### fourier

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

**PHP call:** `Dimensional::fourier(float $alpha, float $t, float $l): float`

### schmidt

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

**PHP call:** `Dimensional::schmidt(float $nu, float $d): float`

### sherwood

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

**PHP call:** `Dimensional::sherwood(float $hm, float $l, float $d): float`

### lewis

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

**PHP call:** `Dimensional::lewis(float $alpha, float $d): float`

### massPeclet

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

**PHP call:** `Dimensional::massPeclet(float $v, float $l, float $d): float`

### grashof

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

**PHP call:** `Dimensional::grashof(float $g, float $beta, float $dt, float $l, float $nu): float`

### rayleigh

**In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

**PHP call:** `Dimensional::rayleigh(float $g, float $beta, float $dt, float $l, float $nu, float $alpha): float`

### richardson

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

**PHP call:** `Dimensional::richardson(float $g, float $beta, float $dt, float $l, float $v): float`

### eckert

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

**PHP call:** `Dimensional::eckert(float $v, float $cp, float $dt): float`

### rank

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

### productDimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

### nullspaceBasis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

### defaultRepeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

### piGroups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

### formatDimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

### parseDimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

### find

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

### catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

### archimedes

**In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

**PHP call:** `Dimensional::archimedes(float $rho, float $drho, float $g, float $l, float $mu): float`

### galilei

**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

**PHP call:** `Dimensional::galilei(float $g, float $l, float $nu): float`

### morton

**In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

**PHP call:** `Dimensional::morton(float $g, float $mu, float $drho, float $rho, float $sigma): float`

### ohnesorge

**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

**PHP call:** `Dimensional::ohnesorge(float $mu, float $rho, float $sigma, float $l): float`

### dean

**In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

**PHP call:** `Dimensional::dean(float $rho, float $v, float $d, float $mu, float $dc): float`

### rossby

**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

**PHP call:** `Dimensional::rossby(float $v, float $f, float $l): float`

### ekman

**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

**PHP call:** `Dimensional::ekman(float $nu, float $f, float $l): float`

### cauchy

**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

**PHP call:** `Dimensional::cauchy(float $rho, float $v, float $kBulk): float`

### stokesNumber

**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

**PHP call:** `Dimensional::stokesNumber(float $tau, float $v, float $l): float`

### hartmann

**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

**PHP call:** `Dimensional::hartmann(float $b, float $l, float $sigmaE, float $mu): float`

### jakob

**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

**PHP call:** `Dimensional::jakob(float $cp, float $dt, float $hFg): float`

### stefan

**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

**PHP call:** `Dimensional::stefan(float $cp, float $dt, float $lF): float`

### graetz

**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

**PHP call:** `Dimensional::graetz(float $v, float $d, float $x, float $alpha): float`

### boiling

**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

**PHP call:** `Dimensional::boiling(float $q, float $massFlux, float $hFg): float`

### damkohler

**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

**PHP call:** `Dimensional::damkohler(float $k, float $l, float $v): float`

### thieleModulus

**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

**PHP call:** `Dimensional::thieleModulus(float $l, float $k, float $d): float`

### massStanton

**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

**PHP call:** `Dimensional::massStanton(float $hm, float $v): float`

### massBiot

**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

**PHP call:** `Dimensional::massBiot(float $hm, float $l, float $d): float`

### repeatingByPreference

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

### isRepeatingSet

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

### piValue

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

### prototypeValue

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

### reynoldsPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds number.

**PHP call:** `Dimensional::reynoldsPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### reynoldsKinematicPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds kinematic number.

**PHP call:** `Dimensional::reynoldsKinematicPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### machPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mach number.

**PHP call:** `Dimensional::machPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### froudePropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the froude number.

**PHP call:** `Dimensional::froudePropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### eulerPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the euler number.

**PHP call:** `Dimensional::eulerPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### strouhalPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the strouhal number.

**PHP call:** `Dimensional::strouhalPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### knudsenPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the knudsen number.

**PHP call:** `Dimensional::knudsenPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### weberPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the weber number.

**PHP call:** `Dimensional::weberPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### capillaryPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the capillary number.

**PHP call:** `Dimensional::capillaryPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### bondPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the bond number.

**PHP call:** `Dimensional::bondPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### prandtlPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the prandtl number.

**PHP call:** `Dimensional::prandtlPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### nusseltPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the nusselt number.

**PHP call:** `Dimensional::nusseltPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### biotPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the biot number.

**PHP call:** `Dimensional::biotPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### pecletPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the peclet number.

**PHP call:** `Dimensional::pecletPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### stantonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stanton number.

**PHP call:** `Dimensional::stantonPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### fourierPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the fourier number.

**PHP call:** `Dimensional::fourierPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### schmidtPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the schmidt number.

**PHP call:** `Dimensional::schmidtPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### sherwoodPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the sherwood number.

**PHP call:** `Dimensional::sherwoodPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### lewisPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the lewis number.

**PHP call:** `Dimensional::lewisPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### massPecletPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass peclet number.

**PHP call:** `Dimensional::massPecletPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### grashofPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the grashof number.

**PHP call:** `Dimensional::grashofPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### rayleighPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rayleigh number.

**PHP call:** `Dimensional::rayleighPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### richardsonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the richardson number.

**PHP call:** `Dimensional::richardsonPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### eckertPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the eckert number.

**PHP call:** `Dimensional::eckertPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### archimedesPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the archimedes number.

**PHP call:** `Dimensional::archimedesPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### galileiPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the galilei number.

**PHP call:** `Dimensional::galileiPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### mortonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the morton number.

**PHP call:** `Dimensional::mortonPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### ohnesorgePropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ohnesorge number.

**PHP call:** `Dimensional::ohnesorgePropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### deanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the dean number.

**PHP call:** `Dimensional::deanPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### rossbyPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rossby number.

**PHP call:** `Dimensional::rossbyPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### ekmanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ekman number.

**PHP call:** `Dimensional::ekmanPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### cauchyPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the cauchy number.

**PHP call:** `Dimensional::cauchyPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### stokesNumberPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stokes number number.

**PHP call:** `Dimensional::stokesNumberPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### hartmannPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the hartmann number.

**PHP call:** `Dimensional::hartmannPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### jakobPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the jakob number.

**PHP call:** `Dimensional::jakobPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### stefanPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stefan number.

**PHP call:** `Dimensional::stefanPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### graetzPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the graetz number.

**PHP call:** `Dimensional::graetzPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### boilingPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the boiling number.

**PHP call:** `Dimensional::boilingPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### damkohlerPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the damkohler number.

**PHP call:** `Dimensional::damkohlerPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### thieleModulusPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the thiele modulus number.

**PHP call:** `Dimensional::thieleModulusPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### massStantonPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass stanton number.

**PHP call:** `Dimensional::massStantonPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### massBiotPropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass biot number.

**PHP call:** `Dimensional::massBiotPropagate(array $value, array $stdDev, ?array $corr = null): UncertainResult`

### reynoldsU

**In plain words:** Calculates the reynolds number with input standard deviations.

**PHP call:** `Dimensional::reynoldsU(Measured $rho, Measured $v, Measured $l, Measured $mu): UncertainResult`

### reynoldsKinematicU

**In plain words:** Calculates the reynolds kinematic number with input standard deviations.

**PHP call:** `Dimensional::reynoldsKinematicU(Measured $v, Measured $l, Measured $nu): UncertainResult`

### machU

**In plain words:** Calculates the mach number with input standard deviations.

**PHP call:** `Dimensional::machU(Measured $v, Measured $c): UncertainResult`

### froudeU

**In plain words:** Calculates the froude number with input standard deviations.

**PHP call:** `Dimensional::froudeU(Measured $v, Measured $g, Measured $l): UncertainResult`

### eulerU

**In plain words:** Calculates the euler number with input standard deviations.

**PHP call:** `Dimensional::eulerU(Measured $dp, Measured $rho, Measured $v): UncertainResult`

### strouhalU

**In plain words:** Calculates the strouhal number with input standard deviations.

**PHP call:** `Dimensional::strouhalU(Measured $f, Measured $l, Measured $v): UncertainResult`

### knudsenU

**In plain words:** Calculates the knudsen number with input standard deviations.

**PHP call:** `Dimensional::knudsenU(Measured $lambda, Measured $l): UncertainResult`

### weberU

**In plain words:** Calculates the weber number with input standard deviations.

**PHP call:** `Dimensional::weberU(Measured $rho, Measured $v, Measured $l, Measured $sigma): UncertainResult`

### capillaryU

**In plain words:** Calculates the capillary number with input standard deviations.

**PHP call:** `Dimensional::capillaryU(Measured $mu, Measured $v, Measured $sigma): UncertainResult`

### bondU

**In plain words:** Calculates the bond number with input standard deviations.

**PHP call:** `Dimensional::bondU(Measured $drho, Measured $g, Measured $l, Measured $sigma): UncertainResult`

### prandtlU

**In plain words:** Calculates the prandtl number with input standard deviations.

**PHP call:** `Dimensional::prandtlU(Measured $cp, Measured $mu, Measured $k): UncertainResult`

### nusseltU

**In plain words:** Calculates the nusselt number with input standard deviations.

**PHP call:** `Dimensional::nusseltU(Measured $h, Measured $l, Measured $k): UncertainResult`

### biotU

**In plain words:** Calculates the biot number with input standard deviations.

**PHP call:** `Dimensional::biotU(Measured $h, Measured $l, Measured $k): UncertainResult`

### pecletU

**In plain words:** Calculates the peclet number with input standard deviations.

**PHP call:** `Dimensional::pecletU(Measured $v, Measured $l, Measured $alpha): UncertainResult`

### stantonU

**In plain words:** Calculates the stanton number with input standard deviations.

**PHP call:** `Dimensional::stantonU(Measured $h, Measured $rho, Measured $v, Measured $cp): UncertainResult`

### fourierU

**In plain words:** Calculates the fourier number with input standard deviations.

**PHP call:** `Dimensional::fourierU(Measured $alpha, Measured $t, Measured $l): UncertainResult`

### schmidtU

**In plain words:** Calculates the schmidt number with input standard deviations.

**PHP call:** `Dimensional::schmidtU(Measured $nu, Measured $d): UncertainResult`

### sherwoodU

**In plain words:** Calculates the sherwood number with input standard deviations.

**PHP call:** `Dimensional::sherwoodU(Measured $hm, Measured $l, Measured $d): UncertainResult`

### lewisU

**In plain words:** Calculates the lewis number with input standard deviations.

**PHP call:** `Dimensional::lewisU(Measured $alpha, Measured $d): UncertainResult`

### massPecletU

**In plain words:** Calculates the mass peclet number with input standard deviations.

**PHP call:** `Dimensional::massPecletU(Measured $v, Measured $l, Measured $d): UncertainResult`

### grashofU

**In plain words:** Calculates the grashof number with input standard deviations.

**PHP call:** `Dimensional::grashofU(Measured $g, Measured $beta, Measured $dt, Measured $l, Measured $nu): UncertainResult`

### rayleighU

**In plain words:** Calculates the rayleigh number with input standard deviations.

**PHP call:** `Dimensional::rayleighU(Measured $g, Measured $beta, Measured $dt, Measured $l, Measured $nu, Measured $alpha): UncertainResult`

### richardsonU

**In plain words:** Calculates the richardson number with input standard deviations.

**PHP call:** `Dimensional::richardsonU(Measured $g, Measured $beta, Measured $dt, Measured $l, Measured $v): UncertainResult`

### eckertU

**In plain words:** Calculates the eckert number with input standard deviations.

**PHP call:** `Dimensional::eckertU(Measured $v, Measured $cp, Measured $dt): UncertainResult`

### archimedesU

**In plain words:** Calculates the archimedes number with input standard deviations.

**PHP call:** `Dimensional::archimedesU(Measured $rho, Measured $drho, Measured $g, Measured $l, Measured $mu): UncertainResult`

### galileiU

**In plain words:** Calculates the galilei number with input standard deviations.

**PHP call:** `Dimensional::galileiU(Measured $g, Measured $l, Measured $nu): UncertainResult`

### mortonU

**In plain words:** Calculates the morton number with input standard deviations.

**PHP call:** `Dimensional::mortonU(Measured $g, Measured $mu, Measured $drho, Measured $rho, Measured $sigma): UncertainResult`

### ohnesorgeU

**In plain words:** Calculates the ohnesorge number with input standard deviations.

**PHP call:** `Dimensional::ohnesorgeU(Measured $mu, Measured $rho, Measured $sigma, Measured $l): UncertainResult`

### deanU

**In plain words:** Calculates the dean number with input standard deviations.

**PHP call:** `Dimensional::deanU(Measured $rho, Measured $v, Measured $d, Measured $mu, Measured $dc): UncertainResult`

### rossbyU

**In plain words:** Calculates the rossby number with input standard deviations.

**PHP call:** `Dimensional::rossbyU(Measured $v, Measured $f, Measured $l): UncertainResult`

### ekmanU

**In plain words:** Calculates the ekman number with input standard deviations.

**PHP call:** `Dimensional::ekmanU(Measured $nu, Measured $f, Measured $l): UncertainResult`

### cauchyU

**In plain words:** Calculates the cauchy number with input standard deviations.

**PHP call:** `Dimensional::cauchyU(Measured $rho, Measured $v, Measured $kBulk): UncertainResult`

### stokesNumberU

**In plain words:** Calculates the stokes number number with input standard deviations.

**PHP call:** `Dimensional::stokesNumberU(Measured $tau, Measured $v, Measured $l): UncertainResult`

### hartmannU

**In plain words:** Calculates the hartmann number with input standard deviations.

**PHP call:** `Dimensional::hartmannU(Measured $b, Measured $l, Measured $sigmaE, Measured $mu): UncertainResult`

### jakobU

**In plain words:** Calculates the jakob number with input standard deviations.

**PHP call:** `Dimensional::jakobU(Measured $cp, Measured $dt, Measured $hFg): UncertainResult`

### stefanU

**In plain words:** Calculates the stefan number with input standard deviations.

**PHP call:** `Dimensional::stefanU(Measured $cp, Measured $dt, Measured $lF): UncertainResult`

### graetzU

**In plain words:** Calculates the graetz number with input standard deviations.

**PHP call:** `Dimensional::graetzU(Measured $v, Measured $d, Measured $x, Measured $alpha): UncertainResult`

### boilingU

**In plain words:** Calculates the boiling number with input standard deviations.

**PHP call:** `Dimensional::boilingU(Measured $q, Measured $massFlux, Measured $hFg): UncertainResult`

### damkohlerU

**In plain words:** Calculates the damkohler number with input standard deviations.

**PHP call:** `Dimensional::damkohlerU(Measured $k, Measured $l, Measured $v): UncertainResult`

### thieleModulusU

**In plain words:** Calculates the thiele modulus number with input standard deviations.

**PHP call:** `Dimensional::thieleModulusU(Measured $l, Measured $k, Measured $d): UncertainResult`

### massStantonU

**In plain words:** Calculates the mass stanton number with input standard deviations.

**PHP call:** `Dimensional::massStantonU(Measured $hm, Measured $v): UncertainResult`

### massBiotU

**In plain words:** Calculates the mass biot number with input standard deviations.

**PHP call:** `Dimensional::massBiotU(Measured $hm, Measured $l, Measured $d): UncertainResult`
<!-- gen_php:sections end -->

## Release notes

- 0.1.2: first release of the PHP package. It has a method for every function of the C library, except the two that are named above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number forms supplied separately

| C function | Reason |
| --- | --- |
| `rm_dimensional_grashof_ratio` | the forms of this language come with its own task |
| `rm_dimensional_grashof_i64` | the forms of this language come with its own task |
| `rm_dimensional_rayleigh_ratio` | the forms of this language come with its own task |
| `rm_dimensional_rayleigh_i64` | the forms of this language come with its own task |
| `rm_dimensional_richardson_ratio` | the forms of this language come with its own task |
| `rm_dimensional_richardson_i64` | the forms of this language come with its own task |
| `rm_dimensional_eckert_ratio` | the forms of this language come with its own task |
| `rm_dimensional_eckert_i64` | the forms of this language come with its own task |
| `rm_dimensional_reynolds_ratio` | the forms of this language come with its own task |
| `rm_dimensional_reynolds_i64` | the forms of this language come with its own task |
| `rm_dimensional_reynolds_kinematic_ratio` | the forms of this language come with its own task |
| `rm_dimensional_reynolds_kinematic_i64` | the forms of this language come with its own task |
| `rm_dimensional_mach_ratio` | the forms of this language come with its own task |
| `rm_dimensional_mach_i64` | the forms of this language come with its own task |
| `rm_dimensional_froude_ratio` | the forms of this language come with its own task |
| `rm_dimensional_froude_i64` | the forms of this language come with its own task |
| `rm_dimensional_euler_ratio` | the forms of this language come with its own task |
| `rm_dimensional_euler_i64` | the forms of this language come with its own task |
| `rm_dimensional_strouhal_ratio` | the forms of this language come with its own task |
| `rm_dimensional_strouhal_i64` | the forms of this language come with its own task |
| `rm_dimensional_weber_ratio` | the forms of this language come with its own task |
| `rm_dimensional_weber_i64` | the forms of this language come with its own task |
| `rm_dimensional_capillary_ratio` | the forms of this language come with its own task |
| `rm_dimensional_capillary_i64` | the forms of this language come with its own task |
| `rm_dimensional_bond_ratio` | the forms of this language come with its own task |
| `rm_dimensional_bond_i64` | the forms of this language come with its own task |
| `rm_dimensional_archimedes_ratio` | the forms of this language come with its own task |
| `rm_dimensional_archimedes_i64` | the forms of this language come with its own task |
| `rm_dimensional_galilei_ratio` | the forms of this language come with its own task |
| `rm_dimensional_galilei_i64` | the forms of this language come with its own task |
| `rm_dimensional_morton_ratio` | the forms of this language come with its own task |
| `rm_dimensional_morton_i64` | the forms of this language come with its own task |
| `rm_dimensional_ohnesorge_ratio` | the forms of this language come with its own task |
| `rm_dimensional_ohnesorge_i64` | the forms of this language come with its own task |
| `rm_dimensional_dean_ratio` | the forms of this language come with its own task |
| `rm_dimensional_dean_i64` | the forms of this language come with its own task |
| `rm_dimensional_rossby_ratio` | the forms of this language come with its own task |
| `rm_dimensional_rossby_i64` | the forms of this language come with its own task |
| `rm_dimensional_ekman_ratio` | the forms of this language come with its own task |
| `rm_dimensional_ekman_i64` | the forms of this language come with its own task |
| `rm_dimensional_cauchy_ratio` | the forms of this language come with its own task |
| `rm_dimensional_cauchy_i64` | the forms of this language come with its own task |
| `rm_dimensional_stokes_number_ratio` | the forms of this language come with its own task |
| `rm_dimensional_stokes_number_i64` | the forms of this language come with its own task |
| `rm_dimensional_hartmann_ratio` | the forms of this language come with its own task |
| `rm_dimensional_hartmann_i64` | the forms of this language come with its own task |
| `rm_dimensional_prandtl_ratio` | the forms of this language come with its own task |
| `rm_dimensional_prandtl_i64` | the forms of this language come with its own task |
| `rm_dimensional_nusselt_ratio` | the forms of this language come with its own task |
| `rm_dimensional_nusselt_i64` | the forms of this language come with its own task |
| `rm_dimensional_biot_ratio` | the forms of this language come with its own task |
| `rm_dimensional_biot_i64` | the forms of this language come with its own task |
| `rm_dimensional_peclet_ratio` | the forms of this language come with its own task |
| `rm_dimensional_peclet_i64` | the forms of this language come with its own task |
| `rm_dimensional_stanton_ratio` | the forms of this language come with its own task |
| `rm_dimensional_stanton_i64` | the forms of this language come with its own task |
| `rm_dimensional_fourier_ratio` | the forms of this language come with its own task |
| `rm_dimensional_fourier_i64` | the forms of this language come with its own task |
| `rm_dimensional_jakob_ratio` | the forms of this language come with its own task |
| `rm_dimensional_jakob_i64` | the forms of this language come with its own task |
| `rm_dimensional_stefan_ratio` | the forms of this language come with its own task |
| `rm_dimensional_stefan_i64` | the forms of this language come with its own task |
| `rm_dimensional_graetz_ratio` | the forms of this language come with its own task |
| `rm_dimensional_graetz_i64` | the forms of this language come with its own task |
| `rm_dimensional_boiling_ratio` | the forms of this language come with its own task |
| `rm_dimensional_boiling_i64` | the forms of this language come with its own task |
| `rm_dimensional_schmidt_ratio` | the forms of this language come with its own task |
| `rm_dimensional_schmidt_i64` | the forms of this language come with its own task |
| `rm_dimensional_sherwood_ratio` | the forms of this language come with its own task |
| `rm_dimensional_sherwood_i64` | the forms of this language come with its own task |
| `rm_dimensional_lewis_ratio` | the forms of this language come with its own task |
| `rm_dimensional_lewis_i64` | the forms of this language come with its own task |
| `rm_dimensional_mass_peclet_ratio` | the forms of this language come with its own task |
| `rm_dimensional_mass_peclet_i64` | the forms of this language come with its own task |
| `rm_dimensional_damkohler_ratio` | the forms of this language come with its own task |
| `rm_dimensional_damkohler_i64` | the forms of this language come with its own task |
| `rm_dimensional_thiele_modulus_ratio` | the forms of this language come with its own task |
| `rm_dimensional_thiele_modulus_i64` | the forms of this language come with its own task |
| `rm_dimensional_mass_stanton_ratio` | the forms of this language come with its own task |
| `rm_dimensional_mass_stanton_i64` | the forms of this language come with its own task |
| `rm_dimensional_mass_biot_ratio` | the forms of this language come with its own task |
| `rm_dimensional_mass_biot_i64` | the forms of this language come with its own task |
| `rm_dimensional_reynolds_batch` | the batch calls of this language come with its own task |
| `rm_dimensional_mach_batch` | the batch calls of this language come with its own task |
| `rm_dimensional_prandtl_batch` | the batch calls of this language come with its own task |
| `rm_dimensional_nusselt_batch` | the batch calls of this language come with its own task |
