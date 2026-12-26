# Use numbers with an uncertainty

Use this page when your input is a measurement with a known standard deviation and you want the result to carry one too.

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

## When to use it

Use a number with an uncertainty when each input comes from a measurement and you want the standard deviation (std_dev) of the result. If you do not need it, skip this page. The plain calls in the other guides do all the work.

`std_dev` is one standard deviation of the input, in the unit of the input. For a temperature it is a difference. A `std_dev` of 0 means an exact input. If all inputs are exact, the result has `std_dev` 0.

To change from the plain call, give one measured number (value, std_dev) for each input, in the order of the plain function. The value of the result has the same bits as the plain result.

## Without uncertainty nothing changes

The plain call keeps its signature, its type, its error messages and its speed. It takes no new argument. You install nothing more.

## Plain and uncertain call

Rust, with the same test numbers in both calls. The first call is the plain call.

```rust
use ricemath_dimensional::uncertain::Measured;
use ricemath_dimensional::{reynolds, reynolds_u};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plain = reynolds(998.2_f64, 1.5, 0.05, 1.002e-3)?;
    let speed = Measured::new(1.5, 0.03)?;
    let measured = reynolds_u(
        Measured::exact(998.2_f64),
        speed,
        Measured::exact(0.05),
        Measured::exact(1.002e-3),
    )?;
    println!("plain: {plain}");
    println!("value: {}", measured.value);
    println!("std_dev: {}", measured.std_dev);
    Ok(())
}
```

```text
plain: 74715.56886227545
value: 74715.56886227545
std_dev: 1494.311377245509
```

In Rust, `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the shared types of `ricemath_core::measured`, so a measured value goes between the ricemath libraries with no conversion.

The other languages use the same words. Plain call first, then the call with a measured number:

| Language | Plain | Uncertain |
|---|---|---|
| Java | `Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002)` | `Dimensional.reynolds(Measured.exact(998.2), new Measured(1.5, 0.03), Measured.exact(0.05), Measured.exact(0.001002))` |
| Python | `dim.reynolds(2.0, 3.0, 4.0, 2.0)` | `dim.reynolds(2.0, speed, 4.0, 2.0)`, where `speed` has the attributes `nominal` and `std_dev` |
| C# | `Dimensional.Mach(6.0, 2.0)` | `Dimensional.Mach(new Measured(6.0, 0.3), new Measured(2.0, 0.1))` |
| JavaScript | `m.f64.mach(6, 2)` | `m.f64.mach({value: 6, stdDev: 0.3}, {value: 2, stdDev: 0.1})` |
| Perl | `mach(6, 2)` | `mach({value => 6, std_dev => 0.3}, {value => 2, std_dev => 0.1})` |

In JavaScript, Perl and MATLAB the inputs count as independent. To use correlated inputs, take the gradient from the result and apply your own covariance matrix.

## Warnings

An input that is within 2 standard deviations of the edge of its range gives the full result and a `near_limit` warning that names the input. It is not a failure. In Rust the field `warning` holds `near_limit: mu`. In Java, `warnings()` lists it. In Python it is a `NearLimitWarning`. In JavaScript it goes to `console.warn`. In Perl it goes to `carp`.

Where the formula changes inside 2 standard deviations of the input, the result has a corner. Near a corner the larger +/- is given, with the same warning.

A nominal value outside the range is an error, as in the plain call. A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`.

## An output that is unavailable

Where the output value jumps across a change of formula, that output has no valid +/-. It is unavailable, and the reason is given. The other outputs are normal. A function with only one output gives an error. Then move the input away from the jump, or use the plain call and read the result as an exact number.

## Correlated inputs

Output variance = sum over i and j of g[i] g[j] u[i] u[j] r[i][j], where g are the partial derivatives, u the standard deviations and r the correlation matrix. If you give no matrix, r is the identity matrix and the inputs are independent. The functions with the name ending in `_propagate` in Rust take a correlation matrix.

## The method is first order

The result is a first-order estimate: it uses the slope at the nominal point. For a large std_dev compared to the curvature of the function, the real spread can be different. The corner and jump rules above tell you when the slope changes inside the range.

## Release notes

- Noted that the Rust measured-value types are the shared types of `ricemath_core::measured` (Rust API change for release 0.2.0; package version unchanged).
- Added this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
