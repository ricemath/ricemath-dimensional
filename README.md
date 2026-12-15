# ricemath-dimensional

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb)

This library helps you compare measurements in a calculation.
It finds combinations that give the same answer when you change the units.
For example, you can compare flow in a small test pipe with flow in a larger pipe.
You supply measurements such as speed, pipe width and the fluid's resistance to flow.
The library gives you numbers that help you compare the two flows.
Engineers, scientists and students can use it in their own programs.
The Ada port is in the `ada/` folder; read the [Ada page](docs/ada.md).

This Rust crate does dimensional analysis. It finds Buckingham pi (π) groups with exact rational Gauss-Jordan elimination.
It also calculates named dimensionless numbers, for example Reynolds, Prandtl and Nusselt.

- `no_std`: disable the default `std` feature.
- No allocation: the crate uses buffers that you supply, and fixed arrays.
- No unsafe code.
- All 44 numeric functions accept `f32` and `f64`.
- Same result bits on every platform: all float math uses `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-dimensional
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-dimensional = "0.1"
```

- **Versions:** Rust 1.85 or later, edition 2024. The newest release is 0.1.1.
- **Platforms:** The crate has no code for one platform. It gives the same result bits on every platform.
- **`no_std`:** Use `ricemath-dimensional = { version = "0.1", default-features = false }`.
- **Import:** The crate name in code has an underscore: `use ricemath_dimensional::{find, reynolds};`.
- **Other languages:** This repository also holds an Excel XLL add-in. It is in no package registry. Build it from a checkout as [docs/excel-xll.md](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel-xll.md) gives.
- **Perl:** Install with `cpanm Math::RiceMath::Dimensional`. See [docs/perl.md](docs/perl.md).

## Quick start

This program gets a result. The numbers are test numbers, not material property data:

```rust
use ricemath_dimensional::reynolds;

fn main() -> Result<(), ricemath_dimensional::Error> {
    let density = 2.0_f64; // test number, kg/m^3
    let speed = 3.0; // m/s
    let length = 4.0; // m
    let viscosity = 2.0; // Pa s
    let re = reynolds(density, speed, length, viscosity)?;
    println!("Reynolds number: {re}");
    Ok(())
}
```

```text
Reynolds number: 12
```

This program shows an error. A negative density is not valid:

```rust
use ricemath_dimensional::reynolds;

fn main() -> Result<(), ricemath_dimensional::Error> {
    // The density is negative, so the function gives an error.
    match reynolds(-2.0_f64, 3.0, 4.0, 2.0) {
        Ok(re) => println!("Reynolds number: {re}"),
        Err(error) => println!("Error: {error}"),
    }
    Ok(())
}
```

```text
Error: invalid input rho: must be finite and greater than 0
```

This program looks up a named number by its symbol:

```rust
use ricemath_dimensional::find;

fn main() -> Result<(), ricemath_dimensional::Error> {
    let number = find("Re")?;
    println!("{} is computed by {}", number.name, number.function);
    Ok(())
}
```

```text
Reynolds number is computed by reynolds
```

## Functions

The crate does not convert units. It does not supply property data or correlations.
Use one coherent unit system. The examples use SI units.
Results of the named-number functions are dimensionless (unit 1).
`Dimension` keeps integer powers in the order M, L, T, I, Θ, N, J. It keeps no numerical values in kg, m or s.
The example of each function is the body of a function that returns `Result<(), ricemath_dimensional::Error>`.
The text block after it shows the printed result. The numbers in the examples are test numbers.
These guides explain tasks with more than one function:

- [Find Buckingham pi groups from repeating variables](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/buckingham-pi-groups.md).
- [Compute dimension matrix rank and integer nullspace](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/dimension-matrix-rank-and-nullspace.md).
- [Format and parse SI base dimensions](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/format-and-parse-dimensions.md).
- [Compute Reynolds, Mach, Froude and fluid force numbers](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/reynolds-mach-and-flow-numbers.md).
- [Compute heat transfer and convection numbers](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/heat-transfer-and-convection-numbers.md).
- [Compute mass transfer dimensionless numbers](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/mass-transfer-dimensionless-numbers.md).
- [Look up dimensionless number definitions and factors](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/lookup-dimensionless-number-definitions.md).

The table is the index of the functions. Each name links to its section.

- [`reynolds`](#reynolds): Compares the tendency of a flow to keep moving with its resistance to flow; inputs `rho` (kg/m³), `v` (m/s), `l` (m), `mu` (Pa s).
- [`reynolds_kinematic`](#reynolds_kinematic): Compares the tendency of a flow to keep moving with its resistance to flow; inputs `v` (m/s), `l` (m), `nu` (m²/s).
- [`mach`](#mach): Compares the speed of a flow with the speed of sound; inputs `v` (m/s), `c` (m/s).
- [`froude`](#froude): Compares flow motion with the effect of gravity; inputs `v` (m/s), `g` (m/s²), `l` (m).
- [`euler`](#euler): Compares a pressure difference with the effect of flow motion; inputs `dp` (Pa), `rho` (kg/m³), `v` (m/s).
- [`strouhal`](#strouhal): Compares the rate of a repeated motion with the time for flow to pass a length; inputs `f` (Hz), `l` (m), `v` (m/s).
- [`knudsen`](#knudsen): Compares the distance a molecule travels between collisions with the size of a passage; inputs `lambda` (m), `l` (m).
- [`weber`](#weber): Compares flow motion with the force that holds a liquid surface together; inputs `rho` (kg/m³), `v` (m/s), `l` (m), `sigma` (N/m).
- [`capillary`](#capillary): Compares resistance to flow with the force that holds a liquid surface together; inputs `mu` (Pa s), `v` (m/s), `sigma` (N/m).
- [`bond`](#bond): Compares the effect of gravity with the force that holds a liquid surface together; inputs `drho` (kg/m³), `g` (m/s²), `l` (m), `sigma` (N/m).
- [`archimedes`](#archimedes): Compares the force from a density difference with resistance to flow; inputs `rho` (kg/m³), `drho` (kg/m³), `g` (m/s²), `l` (m), `mu` (Pa s).
- [`galilei`](#galilei): Compares the effect of gravity with resistance to flow; inputs `g` (m/s²), `l` (m), `nu` (m²/s).
- [`morton`](#morton): Combines the effects of gravity, resistance to flow and liquid surface forces; inputs `g` (m/s²), `mu` (Pa s), `drho` (kg/m³), `rho` (kg/m³), `sigma` (N/m).
- [`ohnesorge`](#ohnesorge): Compares resistance to flow with motion and liquid surface forces; inputs `mu` (Pa s), `rho` (kg/m³), `sigma` (N/m), `l` (m).
- [`dean`](#dean): Measures the effect of a bend on flow in a curved pipe; inputs `rho` (kg/m³), `v` (m/s), `d` (m), `mu` (Pa s), `dc` (m).
- [`rossby`](#rossby): Compares flow motion with the turning effect of rotation; inputs `v` (m/s), `f` (rad/s), `l` (m).
- [`ekman`](#ekman): Compares resistance to flow with the turning effect of rotation; inputs `nu` (m²/s), `f` (rad/s), `l` (m).
- [`cauchy`](#cauchy): Compares flow motion with resistance to compression; inputs `rho` (kg/m³), `v` (m/s), `k_bulk` (Pa).
- [`stokes_number`](#stokes_number): Compares the time a particle needs to adjust its speed with the time for flow to pass an object; inputs `tau` (s), `v` (m/s), `l` (m).
- [`hartmann`](#hartmann): Compares magnetic effects with resistance to flow; inputs `b` (T), `l` (m), `sigma_e` (S/m), `mu` (Pa s).
- [`schmidt`](#schmidt): Compares how fast motion spreads with how fast a substance spreads; inputs `nu` (m²/s), `d` (m²/s).
- [`sherwood`](#sherwood): Compares substance transfer at a boundary with spreading by diffusion; inputs `hm` (m/s), `l` (m), `d` (m²/s).
- [`lewis`](#lewis): Compares how fast heat spreads with how fast a substance spreads; inputs `alpha` (m²/s), `d` (m²/s).
- [`mass_peclet`](#mass_peclet): Compares transport by moving fluid with spreading of a substance by diffusion; inputs `v` (m/s), `l` (m), `d` (m²/s).
- [`damkohler`](#damkohler): Compares the rate of a first-order reaction with transport by moving fluid; inputs `k` (1/s), `l` (m), `v` (m/s).
- [`thiele_modulus`](#thiele_modulus): Compares a first-order reaction with spreading inside a material; inputs `l` (m), `k` (1/s), `d` (m²/s).
- [`mass_stanton`](#mass_stanton): Compares substance transfer at a boundary with transport by moving fluid; inputs `hm` (m/s), `v` (m/s).
- [`mass_biot`](#mass_biot): Compares substance transfer at a boundary with spreading inside a solid; inputs `hm` (m/s), `l` (m), `d` (m²/s).
- [`prandtl`](#prandtl): Compares how fast motion spreads with how fast heat spreads; inputs `cp` (J/(kg K), `mu` (Pa s), `k` (W/(m K).
- [`nusselt`](#nusselt): Compares heat transfer at a surface with conduction through the fluid; inputs `h` (W/(m² K), `l` (m), `k` (W/(m K).
- [`biot`](#biot): Compares heat transfer at a surface with conduction inside a solid; inputs `h` (W/(m² K), `l` (m), `k` (W/(m K).
- [`peclet`](#peclet): Compares heat carried by moving fluid with heat spreading by diffusion; inputs `v` (m/s), `l` (m), `alpha` (m²/s).
- [`stanton`](#stanton): Compares heat transfer at a surface with the heat carried by a flow; inputs `h` (W/(m² K), `rho` (kg/m³), `v` (m/s), `cp` (J/(kg K).
- [`fourier`](#fourier): Compares elapsed time with the time for heat to spread across a length; inputs `alpha` (m²/s), `t` (s), `l` (m).
- [`jakob`](#jakob): Compares heat from a temperature change with heat needed for vaporization; inputs `cp` (J/(kg K), `dt` (K), `h_fg` (J/kg).
- [`stefan`](#stefan): Compares heat from a temperature change with heat needed for melting; inputs `cp` (J/(kg K), `dt` (K), `l_f` (J/kg).
- [`graetz`](#graetz): Compares heat carried along a passage with heat spreading across it; inputs `v` (m/s), `d` (m), `x` (m), `alpha` (m²/s).
- [`boiling`](#boiling): Compares heat supplied at a surface with heat needed to vaporize the flowing mass; inputs `q` (W/m²), `mass_flux` (kg/(m² s), `h_fg` (J/kg).
- [`grashof`](#grashof): Compares motion caused by a temperature-related density change with resistance to flow; inputs `g` (m/s²), `beta` (1/K), `dt` (K), `l` (m), `nu` (m²/s).
- [`rayleigh`](#rayleigh): Compares motion caused by heating with the spreading of both heat and motion; inputs `g` (m/s²), `beta` (1/K), `dt` (K), `l` (m), `nu` (m²/s), `alpha` (m²/s).
- [`richardson`](#richardson): Compares motion caused by heating with motion supplied by a flow; inputs `g` (m/s²), `beta` (1/K), `dt` (K), `l` (m), `v` (m/s).
- [`eckert`](#eckert): Compares energy of flow motion with heat from a temperature difference; inputs `v` (m/s), `cp` (J/(kg K), `dt` (K).
- [`rank`](#rank): Counts the independent measurement kinds in a list; inputs `vars`.
- [`product_dimension`](#product_dimension): Finds which units remain in a product of powered quantities; inputs `vars`, `exponents`.
- [`nullspace_basis`](#nullspace_basis): Finds independent ways to combine measurements so their units cancel; inputs `vars`, `out`.
- [`default_repeating`](#default_repeating): Chooses measurements that can cancel the units of the others; inputs `vars`, `out`.
- [`repeating_by_preference`](#repeating_by_preference): Chooses measurements that can cancel the units of the others in your preferred order; inputs `vars`, `order`, `out`.
- [`is_repeating_set`](#is_repeating_set): Checks whether your chosen measurements can cancel all the other units; inputs `vars`, `repeating`.
- [`pi_groups`](#pi_groups): Builds combinations of measurements whose units cancel; inputs `vars`, `repeating`, `out`.
- [`pi_value`](#pi_value): Calculates the value of a combination whose units cancel; inputs `group`, `values` (coherent units matching the group).
- [`prototype_value`](#prototype_value): Finds a measurement for a full-size system that keeps the same comparison number as a model; inputs `group`, `model` (coherent units), `prototype` (same coherent units), `unknown`.
- [`format_dimension`](#format_dimension): Writes the kind of measurement as short text; inputs `d`, `buf` (bytes).
- [`parse_dimension`](#parse_dimension): Reads a kind of measurement from short text; inputs `text` (no physical units).
- [`catalog`](#catalog): Lists the named comparison numbers that have stored definitions.
- [`find`](#find): Looks up the meaning of a named comparison number; inputs `symbol` (text, no physical units).

### `reynolds`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

- **Call:**

```rust,ignore
pub fn reynolds<T: Float>(rho: T, v: T, l: T, mu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `f32` or `f64` | kg/m³ | density | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `mu` | `f32` or `f64` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The reynolds value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::reynolds;
let value = reynolds(2.0_f64, 3.0, 4.0, 5.0)?;
println!("{value}");
Ok(())
```

```text
4.8
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `reynolds_kinematic`

- **In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

- **Call:**

```rust,ignore
pub fn reynolds_kinematic<T: Float>(
    v: T,
    l: T,
    nu: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `nu` | `f32` or `f64` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The reynolds kinematic value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::reynolds_kinematic;
let value = reynolds_kinematic(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `mach`

- **In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

- **Call:**

```rust,ignore
pub fn mach<T: Float>(v: T, c: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `c` | `f32` or `f64` | m/s | speed of sound | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The mach value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::mach;
let value = mach(2.0_f64, 3.0)?;
println!("{value}");
Ok(())
```

```text
0.6666666666666666
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `froude`

- **In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

- **Call:**

```rust,ignore
pub fn froude<T: Float>(v: T, g: T, l: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `g` | `f32` or `f64` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The froude value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::froude;
let value = froude(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
0.5773502691896257
```

- **Method:** Uses scaled products and a square root.


### `euler`

- **In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

- **Call:**

```rust,ignore
pub fn euler<T: Float>(dp: T, rho: T, v: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | `f32` or `f64` | Pa | signed pressure difference | finite, any sign |
| `rho` | `f32` or `f64` | kg/m³ | density | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The euler value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::euler;
let value = euler(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
0.041666666666666664
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `strouhal`

- **In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

- **Call:**

```rust,ignore
pub fn strouhal<T: Float>(f: T, l: T, v: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `f32` or `f64` | Hz | frequency | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The strouhal value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::strouhal;
let value = strouhal(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `knudsen`

- **In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

- **Call:**

```rust,ignore
pub fn knudsen<T: Float>(lambda: T, l: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `f32` or `f64` | m | mean distance between molecular collisions | finite, greater than 0 |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The knudsen value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::knudsen;
let value = knudsen(2.0_f64, 3.0)?;
println!("{value}");
Ok(())
```

```text
0.6666666666666666
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `weber`

- **In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

- **Call:**

```rust,ignore
pub fn weber<T: Float>(rho: T, v: T, l: T, sigma: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `f32` or `f64` | kg/m³ | density | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `sigma` | `f32` or `f64` | N/m | surface tension | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The weber value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::weber;
let value = weber(2.0_f64, 3.0, 4.0, 5.0)?;
println!("{value}");
Ok(())
```

```text
14.4
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `capillary`

- **In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

- **Call:**

```rust,ignore
pub fn capillary<T: Float>(mu: T, v: T, sigma: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `f32` or `f64` | Pa s | dynamic viscosity | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `sigma` | `f32` or `f64` | N/m | surface tension | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The capillary value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::capillary;
let value = capillary(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `bond`

- **In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

- **Call:**

```rust,ignore
pub fn bond<T: Float>(drho: T, g: T, l: T, sigma: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `drho` | `f32` or `f64` | kg/m³ | signed density difference | finite, any sign |
| `g` | `f32` or `f64` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `sigma` | `f32` or `f64` | N/m | surface tension | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The bond value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::bond;
let value = bond(2.0_f64, 3.0, 4.0, 5.0)?;
println!("{value}");
Ok(())
```

```text
19.2
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `archimedes`

- **In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

- **Call:**

```rust,ignore
pub fn archimedes<T: Float>(
    rho: T,
    drho: T,
    g: T,
    l: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `f32` or `f64` | kg/m³ | density | finite, greater than 0 |
| `drho` | `f32` or `f64` | kg/m³ | signed density difference | finite, any sign |
| `g` | `f32` or `f64` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `mu` | `f32` or `f64` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The archimedes value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::archimedes;
let value = archimedes(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
println!("{value}");
Ok(())
```

```text
83.33333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `galilei`

- **In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

- **Call:**

```rust,ignore
pub fn galilei<T: Float>(g: T, l: T, nu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `f32` or `f64` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `nu` | `f32` or `f64` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The galilei value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::galilei;
let value = galilei(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
3.375
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `morton`

- **In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

- **Call:**

```rust,ignore
pub fn morton<T: Float>(
    g: T,
    mu: T,
    drho: T,
    rho: T,
    sigma: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `f32` or `f64` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `mu` | `f32` or `f64` | Pa s | dynamic viscosity | finite, 0 or greater |
| `drho` | `f32` or `f64` | kg/m³ | signed density difference | finite, any sign |
| `rho` | `f32` or `f64` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `f32` or `f64` | N/m | surface tension | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The morton value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::morton;
let value = morton(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
println!("{value}");
Ok(())
```

```text
0.11999999999999998
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `ohnesorge`

- **In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

- **Call:**

```rust,ignore
pub fn ohnesorge<T: Float>(
    mu: T,
    rho: T,
    sigma: T,
    l: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `f32` or `f64` | Pa s | dynamic viscosity | finite, 0 or greater |
| `rho` | `f32` or `f64` | kg/m³ | density | finite, greater than 0 |
| `sigma` | `f32` or `f64` | N/m | surface tension | finite, greater than 0 |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The ohnesorge value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::ohnesorge;
let value = ohnesorge(2.0_f64, 3.0, 4.0, 5.0)?;
println!("{value}");
Ok(())
```

```text
0.2581988897471611
```

- **Method:** Uses scaled products and a square root.


### `dean`

- **In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

- **Call:**

```rust,ignore
pub fn dean<T: Float>(
    rho: T,
    v: T,
    d: T,
    mu: T,
    dc: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `f32` or `f64` | kg/m³ | density | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `d` | `f32` or `f64` | m | pipe diameter | finite, greater than 0 |
| `mu` | `f32` or `f64` | Pa s | dynamic viscosity | finite, greater than 0 |
| `dc` | `f32` or `f64` | m | coil diameter | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The dean value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::dean;
let value = dean(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
println!("{value}");
Ok(())
```

```text
3.919183588453085
```

- **Method:** Uses scaled products and a square root.


### `rossby`

- **In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

- **Call:**

```rust,ignore
pub fn rossby<T: Float>(v: T, f: T, l: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `f` | `f32` or `f64` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The rossby value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::rossby;
let value = rossby(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
0.16666666666666666
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `ekman`

- **In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

- **Call:**

```rust,ignore
pub fn ekman<T: Float>(nu: T, f: T, l: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | `f32` or `f64` | m²/s | kinematic viscosity | finite, 0 or greater |
| `f` | `f32` or `f64` | rad/s | Coriolis parameter, supplied directly | finite, greater than 0 |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The ekman value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::ekman;
let value = ekman(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
0.041666666666666664
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `cauchy`

- **In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

- **Call:**

```rust,ignore
pub fn cauchy<T: Float>(rho: T, v: T, k_bulk: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `f32` or `f64` | kg/m³ | density | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `k_bulk` | `f32` or `f64` | Pa | bulk modulus | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The cauchy value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::cauchy;
let value = cauchy(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
4.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `stokes_number`

- **In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

- **Call:**

```rust,ignore
pub fn stokes_number<T: Float>(tau: T, v: T, l: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `f32` or `f64` | s | particle relaxation time | finite, 0 or greater |
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The stokes number value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::stokes_number;
let value = stokes_number(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `hartmann`

- **In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

- **Call:**

```rust,ignore
pub fn hartmann<T: Float>(
    b: T,
    l: T,
    sigma_e: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `f32` or `f64` | T | magnetic flux density | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `sigma_e` | `f32` or `f64` | S/m | electrical conductivity | finite, 0 or greater |
| `mu` | `f32` or `f64` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The hartmann value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::forces::hartmann;
let value = hartmann(2.0_f64, 3.0, 4.0, 5.0)?;
println!("{value}");
Ok(())
```

```text
5.366563145999495
```

- **Method:** Uses scaled products and a square root.


### `schmidt`

- **In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

- **Call:**

```rust,ignore
pub fn schmidt<T: Float>(nu: T, d: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | `f32` or `f64` | m²/s | kinematic viscosity | finite, greater than 0 |
| `d` | `f32` or `f64` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The schmidt value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::schmidt;
let value = schmidt(2.0_f64, 3.0)?;
println!("{value}");
Ok(())
```

```text
0.6666666666666666
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `sherwood`

- **In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

- **Call:**

```rust,ignore
pub fn sherwood<T: Float>(hm: T, l: T, d: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hm` | `f32` or `f64` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `d` | `f32` or `f64` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The sherwood value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::sherwood;
let value = sherwood(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `lewis`

- **In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

- **Call:**

```rust,ignore
pub fn lewis<T: Float>(alpha: T, d: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `f32` or `f64` | m²/s | thermal diffusivity | finite, greater than 0 |
| `d` | `f32` or `f64` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The lewis value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::lewis;
let value = lewis(2.0_f64, 3.0)?;
println!("{value}");
Ok(())
```

```text
0.6666666666666666
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `mass_peclet`

- **In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

- **Call:**

```rust,ignore
pub fn mass_peclet<T: Float>(v: T, l: T, d: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `d` | `f32` or `f64` | m²/s | mass diffusivity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The mass peclet value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::mass_peclet;
let value = mass_peclet(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `damkohler`

- **In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

- **Call:**

```rust,ignore
pub fn damkohler<T: Float>(k: T, l: T, v: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `f32` or `f64` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The damkohler value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::mass::damkohler;
let value = damkohler(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `thiele_modulus`

- **In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

- **Call:**

```rust,ignore
pub fn thiele_modulus<T: Float>(l: T, k: T, d: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `f32` or `f64` | m | characteristic length | finite, 0 or greater |
| `k` | `f32` or `f64` | 1/s | first-order reaction rate constant | finite, 0 or greater |
| `d` | `f32` or `f64` | m²/s | effective diffusivity inside the material | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The thiele modulus value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::mass::thiele_modulus;
let value = thiele_modulus(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.7320508075688772
```

- **Method:** Uses scaled products and a square root.


### `mass_stanton`

- **In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

- **Call:**

```rust,ignore
pub fn mass_stanton<T: Float>(hm: T, v: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hm` | `f32` or `f64` | m/s | mass transfer coefficient | finite, 0 or greater |
| `v` | `f32` or `f64` | m/s | flow speed | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The mass stanton value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::mass::mass_stanton;
let value = mass_stanton(2.0_f64, 3.0)?;
println!("{value}");
Ok(())
```

```text
0.6666666666666666
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `mass_biot`

- **In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

- **Call:**

```rust,ignore
pub fn mass_biot<T: Float>(hm: T, l: T, d: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hm` | `f32` or `f64` | m/s | mass transfer coefficient | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `d` | `f32` or `f64` | m²/s | diffusivity inside the solid | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The mass biot value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::mass::mass_biot;
let value = mass_biot(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `prandtl`

- **In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

- **Call:**

```rust,ignore
pub fn prandtl<T: Float>(cp: T, mu: T, k: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `f32` or `f64` | Pa s | dynamic viscosity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The prandtl value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::prandtl;
let value = prandtl(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `nusselt`

- **In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

- **Call:**

```rust,ignore
pub fn nusselt<T: Float>(h: T, l: T, k: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The nusselt value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::nusselt;
let value = nusselt(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `biot`

- **In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

- **Call:**

```rust,ignore
pub fn biot<T: Float>(h: T, l: T, k: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The biot value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::biot;
let value = biot(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `peclet`

- **In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

- **Call:**

```rust,ignore
pub fn peclet<T: Float>(v: T, l: T, alpha: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `alpha` | `f32` or `f64` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The peclet value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::peclet;
let value = peclet(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `stanton`

- **In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

- **Call:**

```rust,ignore
pub fn stanton<T: Float>(h: T, rho: T, v: T, cp: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `f32` or `f64` | kg/m³ | density | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The stanton value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::stanton;
let value = stanton(2.0_f64, 3.0, 4.0, 5.0)?;
println!("{value}");
Ok(())
```

```text
0.03333333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `fourier`

- **In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

- **Call:**

```rust,ignore
pub fn fourier<T: Float>(alpha: T, t: T, l: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `f32` or `f64` | m²/s | thermal diffusivity | finite, greater than 0 |
| `t` | `f32` or `f64` | s | elapsed time | finite, 0 or greater |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The fourier value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::fourier;
let value = fourier(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
0.375
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `jakob`

- **In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

- **Call:**

```rust,ignore
pub fn jakob<T: Float>(cp: T, dt: T, h_fg: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dt` | `f32` or `f64` | K | wall temperature minus saturation temperature | finite, any sign |
| `h_fg` | `f32` or `f64` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The jakob value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::heat::jakob;
let value = jakob(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `stefan`

- **In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

- **Call:**

```rust,ignore
pub fn stefan<T: Float>(cp: T, dt: T, l_f: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dt` | `f32` or `f64` | K | signed temperature difference | finite, any sign |
| `l_f` | `f32` or `f64` | J/kg | latent heat of melting | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The stefan value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::heat::stefan;
let value = stefan(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
1.5
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `graetz`

- **In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

- **Call:**

```rust,ignore
pub fn graetz<T: Float>(v: T, d: T, x: T, alpha: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `d` | `f32` or `f64` | m | pipe diameter | finite, greater than 0 |
| `x` | `f32` or `f64` | m | distance from the entrance | finite, greater than 0 |
| `alpha` | `f32` or `f64` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The graetz value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::heat::graetz;
let value = graetz(2.0_f64, 3.0, 4.0, 5.0)?;
println!("{value}");
Ok(())
```

```text
0.9
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `boiling`

- **In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

- **Call:**

```rust,ignore
pub fn boiling<T: Float>(
    q: T,
    mass_flux: T,
    h_fg: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `f32` or `f64` | W/m² | heat flux at the surface | finite, 0 or greater |
| `h_fg` | `f32` or `f64` | J/kg | latent heat of vaporization | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The boiling value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::heat::boiling;
let value = boiling(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
0.16666666666666666
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `grashof`

- **In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

- **Call:**

```rust,ignore
pub fn grashof<T: Float>(
    g: T,
    beta: T,
    dt: T,
    l: T,
    nu: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `f32` or `f64` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `f32` or `f64` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `f32` or `f64` | K | signed temperature difference | finite, any sign |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `nu` | `f32` or `f64` | m²/s | kinematic viscosity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The grashof value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::grashof;
let value = grashof(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
println!("{value}");
Ok(())
```

```text
83.33333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `rayleigh`

- **In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

- **Call:**

```rust,ignore
pub fn rayleigh<T: Float>(
    g: T,
    beta: T,
    dt: T,
    l: T,
    nu: T,
    alpha: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `f32` or `f64` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `f32` or `f64` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `f32` or `f64` | K | signed temperature difference | finite, any sign |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `nu` | `f32` or `f64` | m²/s | kinematic viscosity | finite, greater than 0 |
| `alpha` | `f32` or `f64` | m²/s | thermal diffusivity | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The rayleigh value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::rayleigh;
let value = rayleigh(2.0_f64, 3.0, 4.0, 5.0, 6.0, 7.0)?;
println!("{value}");
Ok(())
```

```text
71.42857142857143
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `richardson`

- **In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

- **Call:**

```rust,ignore
pub fn richardson<T: Float>(
    g: T,
    beta: T,
    dt: T,
    l: T,
    v: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `f32` or `f64` | m/s² | acceleration due to gravity | finite, greater than 0 |
| `beta` | `f32` or `f64` | 1/K | thermal expansion coefficient | finite, any sign |
| `dt` | `f32` or `f64` | K | signed temperature difference | finite, any sign |
| `l` | `f32` or `f64` | m | characteristic length | finite, greater than 0 |
| `v` | `f32` or `f64` | m/s | flow speed | finite, greater than 0 |

- **Result:** `Result<T, Error>`. The richardson value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::richardson;
let value = richardson(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
println!("{value}");
Ok(())
```

```text
3.3333333333333335
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `eckert`

- **In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

- **Call:**

```rust,ignore
pub fn eckert<T: Float>(v: T, cp: T, dt: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f32` or `f64` | m/s | flow speed | finite, 0 or greater |
| `dt` | `f32` or `f64` | K | signed temperature difference | finite, any sign, but not 0 |

- **Result:** `Result<T, Error>`. The eckert value (unit 1).

- **Errors:**

- `Error::InvalidInput { name, reason }`: An input breaks its listed rule, or the result overflows the chosen float type. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::eckert;
let value = eckert(2.0_f64, 3.0, 4.0)?;
println!("{value}");
Ok(())
```

```text
0.3333333333333333
```

- **Method:** Uses a scaled product of factors divided by a scaled product of factors.


### `rank`

- **In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

- **Call:**

```rust,ignore
pub fn rank(vars: &[Dimension]) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | `&[Dimension]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |

- **Result:** `Result<usize, Error>`. The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.

`Dimension` holds the kind of a measurement as seven whole-number powers of the SI base quantities.
These are the public items of `Dimension` and the matrix types:

- `exponents`: `[i32; 7]`. The powers of mass M, length L, time T, electric current I, temperature Θ, amount of substance N and luminous intensity J, in this order.
- Constants such as `Dimension::LENGTH`, `Dimension::SPEED` and `Dimension::PRESSURE`. `Dimension::DIMENSIONLESS` has seven zero powers.
- `Dimension::new(m, l, t, i, theta, n, j)` builds a dimension from seven powers.
- `BASE_COUNT` (7) and `BASE_SYMBOLS` (`["M", "L", "T", "I", "Θ", "N", "J"]`) give the number and the symbols of the base quantities.
- `MAX_VARIABLES` (16) is the largest number of variables. `MAX_EXPONENT` (16) is the largest size of a base power.
- `Echelon` holds an exact reduced matrix. Its methods are `Echelon::new`, `rank`, `variables`, `pivots` and `entry`.

The methods of `Dimension`, `Rational` and `Echelon` have their own rows in the [shared function reference](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/functions.md).

- **Errors:**

- `Error::InvalidInput { name, reason }`: The variable list breaks its listed limits. Read `name` in the error and correct that input.

- **Example:**

```rust
use ricemath_dimensional::{Dimension, rank};
let vars = [Dimension::AREA, Dimension::LENGTH];
let r = rank(&vars)?;
println!("rank = {r}");
Ok(())
```

```text
rank = 1
```

- **Method:** Uses exact rational row reduction.


### `product_dimension`

- **In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

- **Call:**

```rust,ignore
pub fn product_dimension(
    vars: &[Dimension],
    exponents: &[i64],
) -> Result<Dimension, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | `&[Dimension]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `exponents` | `&[i64]` | unit 1 | one `i64` power for each variable | every `i64` value is allowed |

- **Result:** `Result<Dimension, Error>`. The dimension of the product.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::{Dimension, product_dimension};
let vars = [
    Dimension::DENSITY,
    Dimension::SPEED,
    Dimension::LENGTH,
    Dimension::DYNAMIC_VISCOSITY,
];
let d = product_dimension(&vars, &[1, 1, 1, -1])?;
println!("{:?}", d.exponents);
Ok(())
```

```text
[0, 0, 0, 0, 0, 0, 0]
```

- **Method:** Sums the weighted dimension exponents in wider integer arithmetic.


### `nullspace_basis`

- **In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

- **Call:**

```rust,ignore
pub fn nullspace_basis(
    vars: &[Dimension],
    out: &mut [[i64; MAX_VARIABLES]],
) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | `&[Dimension]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `out` | `&mut [[i64; MAX_VARIABLES]]` | unit 1 | output rows of 16 `i64` entries | at least variable count minus rank rows |

- **Result:** `Result<usize, Error>`. The number of rows written; each row holds integer powers, with unused entries zero and later rows unchanged.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The variables are invalid, output space is short, or an exact result exceeds its integer range. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::{Dimension, MAX_VARIABLES, nullspace_basis};
let vars = [
    Dimension::DENSITY,
    Dimension::SPEED,
    Dimension::LENGTH,
    Dimension::DYNAMIC_VISCOSITY,
];
let mut basis = [[0_i64; MAX_VARIABLES]; MAX_VARIABLES];
let count = nullspace_basis(&vars, &mut basis)?;
println!("groups: {count}; powers: {:?}", &basis[0][..vars.len()]);
Ok(())
```

```text
groups: 1; powers: [-1, -1, -1, 1]
```

- **Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.


### `default_repeating`

- **In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

- **Call:**

```rust,ignore
pub fn default_repeating(
    vars: &[Dimension],
    out: &mut [usize],
) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | `&[Dimension]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `out` | `&mut [usize]` | unit 1 | an index buffer with at least rank entries | none |

- **Result:** `Result<usize, Error>`. The count written; the first independent variable indices, in input order; later entries are unchanged.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The variables are invalid or output space is short. Read `name` in the error and correct that input.

- **Example:**

```rust
use ricemath_dimensional::{Dimension, MAX_VARIABLES, default_repeating};
let vars = [
    Dimension::DENSITY,
    Dimension::SPEED,
    Dimension::LENGTH,
    Dimension::DYNAMIC_VISCOSITY,
];
let mut out = [0_usize; MAX_VARIABLES];
let count = default_repeating(&vars, &mut out)?;
println!("{:?}", &out[..count]);
Ok(())
```

```text
[0, 1, 2]
```

- **Method:** Uses exact rational row reduction.


### `repeating_by_preference`

- **In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

- **Call:**

```rust,ignore
pub fn repeating_by_preference(
    vars: &[Dimension],
    order: &[usize],
    out: &mut [usize],
) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | `&[Dimension]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `order` | `&[usize]` | unit 1 | every variable index exactly once, in preference order | none |
| `out` | `&mut [usize]` | unit 1 | an index buffer with at least rank entries | none |

- **Result:** `Result<usize, Error>`. The count written; independent variable indices in preference order, with later entries unchanged.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The variables are invalid, order is not a permutation, or output space is short. Read `name` in the error and correct that input.

- **Example:**

```rust
use ricemath_dimensional::{
    Dimension, MAX_VARIABLES, pi::repeating_by_preference,
};
let vars = [
    Dimension::DENSITY,
    Dimension::SPEED,
    Dimension::LENGTH,
    Dimension::DYNAMIC_VISCOSITY,
];
let mut out = [0_usize; MAX_VARIABLES];
let count = repeating_by_preference(&vars, &[3, 2, 1, 0], &mut out)?;
println!("{:?}", &out[..count]);
Ok(())
```

```text
[3, 2, 1]
```

- **Method:** Uses exact rational row reduction.


### `is_repeating_set`

- **In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

- **Call:**

```rust,ignore
pub fn is_repeating_set(
    vars: &[Dimension],
    repeating: &[usize],
) -> Result<bool, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | `&[Dimension]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `repeating` | `&[usize]` | unit 1 | distinct indices, each less than the variable count | none |

- **Result:** `Result<bool, Error>`. True for an independent set of rank variables; false for dependent sets or a wrong count.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The variables are invalid or an index is repeated or outside the variable list. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::{Dimension, pi::is_repeating_set};
let vars = [
    Dimension::DENSITY,
    Dimension::SPEED,
    Dimension::LENGTH,
    Dimension::DYNAMIC_VISCOSITY,
];
let good = is_repeating_set(&vars, &[0, 1, 2])?;
println!("{good}");
Ok(())
```

```text
true
```

- **Method:** Uses exact rational row reduction.


### `pi_groups`

- **In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

- **Call:**

```rust,ignore
pub fn pi_groups(
    vars: &[Dimension],
    repeating: &[usize],
    out: &mut [[Rational; MAX_VARIABLES]],
) -> Result<usize, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vars` | `&[Dimension]` | unit 1 | 1 to 16 dimensions | each base exponent is from -16 to 16 |
| `repeating` | `&[usize]` | unit 1 | rank distinct valid variable indices | their dimensions must be independent |
| `out` | `&mut [[Rational; MAX_VARIABLES]]` | unit 1 | rows of 16 rational powers | at least variable count minus rank rows |

- **Result:** `Result<usize, Error>`. The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and later rows unchanged.

`Rational` is an exact fraction. Its fields are private. Read them with the methods `numer` and `denom`.
The constants `Rational::ZERO` and `Rational::ONE` and the builders `Rational::from_int` and `Rational::new(numer, denom)` make values.
The fraction is always reduced and its denominator is positive.
`Rational` also has the checked methods `checked_add`, `checked_sub`, `checked_mul`, `checked_div` and `checked_neg`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::{
    Dimension, MAX_VARIABLES, Rational, pi_groups,
};
let vars = [Dimension::AREA, Dimension::LENGTH];
let mut groups = [[Rational::ZERO; MAX_VARIABLES]; MAX_VARIABLES];
let count = pi_groups(&vars, &[1], &mut groups)?;
println!("groups: {count}");
for power in &groups[0][..vars.len()] {
    println!("power {}/{}", power.numer(), power.denom());
}
Ok(())
```

```text
groups: 1
power 1/1
power -2/1
```

- **Method:** Uses exact rational row reduction.


### `pi_value`

- **In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

- **Call:**

```rust,ignore
pub fn pi_value<T: Float>(
    group: &[Rational],
    values: &[T],
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `group` | `&[Rational]` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
| `values` | `&[T]` | coherent units matching the group | one finite, positive value for each power | none |

- **Result:** `Result<T, Error>`. The group value (unit 1 for powers that cancel the input dimensions).

- **Errors:**

- `Error::InvalidInput { name, reason }`: The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::{Rational, pi::pi_value};
let group = [
    Rational::ONE,
    Rational::ONE,
    Rational::ONE,
    Rational::from_int(-1),
];
let value = pi_value(&group, &[2.0_f64, 3.0, 4.0, 2.0])?;
println!("{value}");
Ok(())
```

```text
12
```

- **Method:** Uses scaled products and a square root for half-integer powers.


### `prototype_value`

- **In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

- **Call:**

```rust,ignore
pub fn prototype_value<T: Float>(
    group: &[Rational],
    model: &[T],
    prototype: &[T],
    unknown: usize,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `group` | `&[Rational]` | unit 1 | 1 to 16 rational powers | reduced denominators 1 or 2, with powers from -16 to 16 |
| `model` | `&[T]` | coherent units | one finite, positive measurement per power | none |
| `prototype` | `&[T]` | same coherent units | one finite, positive measurement per power, including a positive placeholder at the unknown position | none |
| `unknown` | `usize` | unit 1 | a valid group index whose power is 1 or -1 | none |

- **Result:** `Result<T, Error>`. The unknown prototype measurement, in the same unit as that model entry.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The group, model, prototype or unknown breaks its listed rules, or the result overflows. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::{Rational, pi::prototype_value};
let group = [
    Rational::ONE,
    Rational::ONE,
    Rational::ONE,
    Rational::from_int(-1),
];
let model = [2.0_f64, 3.0, 4.0, 2.0];
let prototype = [2.0_f64, 1.0, 8.0, 2.0];
let speed = prototype_value(&group, &model, &prototype, 1)?;
println!("{speed}");
Ok(())
```

```text
1.5
```

- **Method:** Solves the equal group values with scaled products and a square root.


### `format_dimension`

- **In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

- **Call:**

```rust,ignore
pub fn format_dimension(
    d: Dimension,
    buf: &mut [u8],
) -> Result<&str, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `Dimension` | unit 1 | any dimension with `i32` exponents | none |
| `buf` | `&mut [u8]` | bytes | a writable buffer large enough for the complete UTF-8 text | none |

- **Result:** `Result<&str, Error>`. Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The buffer is too short. Read `name` in the error and correct that input.

- **Example:**

```rust
use ricemath_dimensional::{Dimension, format_dimension};
let mut buffer = [0_u8; 64];
let text = format_dimension(Dimension::PRESSURE, &mut buffer)?;
println!("{text}");
Ok(())
```

```text
M L^-1 T^-2
```

- **Method:** Writes nonzero powers in base-quantity order.


### `parse_dimension`

- **In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

- **Call:**

```rust,ignore
pub fn parse_dimension(text: &str) -> Result<Dimension, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `&str` | no physical units | `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^` | `Theta` also means `Θ`; separators are spaces, `*` or `·` |

- **Result:** `Result<Dimension, Error>`. The parsed dimension; repeated symbols have their powers added.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`. Read `name` in the error and correct that input.
- `Error::NoValue { reason }`: The result does not fit its type. Use smaller values, or use `f64` instead of `f32`.

- **Example:**

```rust
use ricemath_dimensional::parse_dimension;
let d = parse_dimension("M L^-1 T^-2")?;
println!("{:?}", d.exponents);
Ok(())
```

```text
[1, -1, -2, 0, 0, 0, 0]
```

- **Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.


### `catalog`

- **In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

- **Call:**

```rust,ignore
pub fn catalog() -> &'static [Number]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | - | - | The function takes no input. | - |

- **Result:** `&'static [Number]`. A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms.

`catalog` returns entries of the type `Number`. Each `Number` has these fields:

- `symbol`: `&'static str`. The exact, case-sensitive symbol, for example `Re`.
- `name`: `&'static str`. The name of the number.
- `function`: `&'static str`. The name of the crate function that computes the number.
- `definition`: `&'static str`. The defining formula as text.
- `denominator`: `i32`. The common denominator of the powers (2 for Froude, 1 for the others).
- `factors`: `&'static [Factor]`. The factors of the number.

Each `Factor` has the fields `name` (`&'static str`, the argument name in the function), `dimension` (`Dimension`, the dimension of the argument) and `exponent` (`i32`, the numerator of the power; the power is `exponent / denominator`).

- **Errors:**

- `Error::InvalidInput { name, reason }`: Never. Read `name` in the error and correct that input.

- **Example:**

```rust
use ricemath_dimensional::catalog;
let all = catalog();
println!("{} entries; the first is {}", all.len(), all[0].name);
Ok(())
```

```text
23 entries; the first is Reynolds number
```

- **Method:** Returns a fixed table of definitions.


### `find`

- **In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

- **Call:**

```rust,ignore
pub fn find(symbol: &str) -> Result<&'static Number, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `symbol` | `&str` | text, no physical units | an exact catalog symbol such as `Re` | case and spaces matter |

- **Result:** `Result<&'static Number, Error>`. A borrowed definition with its name, calculation function and factors.

- **Errors:**

- `Error::InvalidInput { name, reason }`: The symbol is not in the catalog. Read `name` in the error and correct that input.

- **Example:**

```rust
use ricemath_dimensional::find;
let number = find("Re")?;
println!("{} is computed by {}", number.name, number.function);
Ok(())
```

```text
Reynolds number is computed by reynolds
```

- **Method:** Searches the fixed table for an exact symbol match.

## Errors

Every function that can fail returns `Result<_, Error>`. `Error` is non-exhaustive. `Error` implements `Display`.

- `Error::InvalidInput { name, reason }` identifies the first invalid argument in signature order. NaN and infinity are invalid. Malformed dimension text, unknown catalog symbols, invalid repeating sets and short output buffers also give this error.
- `Error::NoValue { reason }` tells that a float result is not finite in the selected type, or that an exact result is outside its integer range. Parsing a sum of dimension exponents can give this error.

What to correct:

- Lengths, properties, gravity and denominator speeds must be positive.
- Numerator speeds, frequency, time and transfer coefficients can be zero.
- Pressure, density and temperature differences and expansion coefficients can have either sign.
- `eckert` requires a nonzero `dt`.
- Matrix functions accept 1 to 16 variables. Each base exponent has a magnitude of at most 16.
- Output slices must have space for the result.
- Repeating indices must be distinct, in range and independent. Their count must equal the rank.

Each [specification](https://github.com/ricemath/ricemath-dimensional/blob/main/spec/) gives the exact rules in argument order.

## Number types

The 44 numeric functions accept `f32` and `f64` through the sealed `Float` trait.
Choose the type with a suffix, for example `2.0_f32` or `2.0_f64`.
A result can overflow one type and fit the other.
The other functions use `Dimension`, `Rational` (exact fractions), `usize` (positions), `i64` (powers) and text.

## Accuracy

We compared the results of the functions with results from independent programs:

- The [validation report](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/validation-report.json) records 660 rows for each float type, with 311 error rows each. It also records 501 exact rows, with 194 error rows.
- For floats, the mpmath package calculated the expected results. For exact results, Python `Fraction` did.
- A second check used logarithmic products or integer determinants.
- A third check used the fluids, numpy and scipy packages: 315 `f64` rows, 329 `f32` rows and 196 exact rows.
- Text notation and catalog rows have no independent package check.
- Rust tests check properties and identities. The report does not count these tests.

The largest reported error is 0.8936 for `f64` and 1.022 for `f32`. The unit of the error is `eps * |expected| + tiny`.
`eps` is the size of the smallest step of the float type.
These are measured errors, not general guarantees of relative error.
Exact results compare without rounding.
Run `nice -n 10 tools/gate.sh` in a checkout to replay the validation and to check examples, lints, docs and host `no_std` tests.

## Sources

The methods are textbook mathematics:

- Buckingham's pi theorem and dimensional analysis.
- Gauss-Jordan elimination over rational numbers, with Hadamard's determinant bound.
- The seven SI base quantity symbols, as commonly known.
- The definitions of the named numbers from fluid mechanics, heat transfer and mass transfer.

The authors wrote the code new from these methods. They did not read the text of the textbooks or of the SI Brochure.
They did not read the code of any other units library.
The test results come from the packages mpmath, numpy, scipy and fluids, used as programs only.
[PROVENANCE.md](https://github.com/ricemath/ricemath-dimensional/blob/main/PROVENANCE.md) has the sources, their licences and the citation table.
[NOTICE](https://github.com/ricemath/ricemath-dimensional/blob/main/NOTICE) records the validation packages and their licences.
This page states no equation, page or standard number beyond the recorded citations.

## Release notes

The newest release is first. [CHANGELOG.md](https://github.com/ricemath/ricemath-dimensional/blob/main/CHANGELOG.md) has the full list, with the notes of the other languages.

### Not yet released

- Additional Rust module functions compare reaction with transport, curved-pipe flow,
  rotation, magnetic effects, boiling and melting.
- Rust module functions let you choose repeating variables by preference, check a chosen
  set, calculate a pi group value and match a measurement between a model and a prototype.
- The shared function reference explains each function in plain words and gives its input limits.

### 0.1.1 (2026-12-08)

- The `ricemath-dimensional` crate is available on crates.io as version 0.1.1.
  It provides the dimensional analysis and named numbers described below.

### 0.1.0 (2026-12-07)

- Describe quantities with `Dimension`, using powers of the seven SI base quantities.
  Combine dimensions with checked products, quotients and integer powers.
- Keep fractions exact with checked `Rational` arithmetic.
- Count independent dimensions with `rank` and inspect an exact reduced matrix with `Echelon`.
- Find integer powers whose units cancel with `nullspace_basis`.
  Choose repeating variables with `default_repeating` and build groups with `pi_groups`.
- Check the dimension of a product with `product_dimension`.
- Read and write dimension text with `parse_dimension` and `format_dimension`.
- Browse named-number definitions with `catalog` and look up a symbol with `find`.
- Calculate flow numbers with `reynolds`, `reynolds_kinematic`, `mach`, `froude` and `euler`.
- Compare fluid forces with `strouhal`, `knudsen`, `weber`, `capillary` and `bond`.
- Compare substance transfer with `schmidt`, `sherwood`, `lewis` and `mass_peclet`.
- Compare heat transfer with `prandtl`, `nusselt`, `biot`, `peclet`, `stanton` and `fourier`.
- Compare heating and flow with `grashof`, `rayleigh`, `richardson` and `eckert`.
- All 24 named-number functions accept `f32` or `f64` and return input errors by argument name.
  Scaled arithmetic handles extreme factors without intermediate overflow.
- Use the crate without `std` by disabling the default feature.
  The library uses caller buffers, allocates no memory and has no unsafe code.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
