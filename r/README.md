# dimensional, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb)

This library helps you compare measurements in a calculation. It finds combinations that give the same answer when you change the units. For example, you can compare flow in a small test pipe with flow in a larger pipe. It also computes named numbers, such as the Reynolds number. It does not convert units and holds no material data.

## Install

The package has no release on CRAN. Build it from the source code. You need R 4.0 or later, a C compiler and Rust (cargo). These steps are for Linux.

```sh
git clone https://github.com/ricemath/ricemath-dimensional.git
cd ricemath-dimensional
cargo build --release -p ricemath-dimensional-capi
export RICEMATH_DIMENSIONAL_INCLUDE="$PWD/capi/include"
export RICEMATH_DIMENSIONAL_LIB="$PWD/target/release/libricemath_dimensional_capi.a"
R CMD INSTALL --preclean r
```

## Example

```r
library(ricemathdimensional)
print(reynolds(998.2, 1.5, 0.05, 0.001002))
# One row for each measurement: density, speed, width, viscosity.
vars <- list(c(1, -3, 0, 0, 0, 0, 0), c(0, 1, -1, 0, 0, 0, 0),
             c(0, 1, 0, 0, 0, 0, 0), c(1, -1, -1, 0, 0, 0, 0))
print(pi_groups(vars, default_repeating(vars)))
result <- tryCatch(mach(1, 0), ricemath_error = function(e) conditionMessage(e))
print(result)
```

The output is:

```text
[1] 74715.57
     [,1] [,2] [,3] [,4]
[1,] "-1" "-1" "-1" "1" 
[1] "invalid_input: c: must be finite and greater than 0"
```

## Errors

A call that cannot give an answer raises an R error. Your R session continues. Catch it with `tryCatch` and the class `ricemath_error`.

- `ricemath_invalid_input`: an input breaks its rule. `e$field` names the input and `e$reason` says why.
- `ricemath_no_value`: the inputs are accepted, but the result does not fit in the number type.

The message reads: kind, input name, reason. A call with the wrong kind of R value, such as text for a number, raises an ordinary R error.

## Functions

Units are SI coherent units. A dimension is 7 exponents, in the order M L T I Theta N J (mass, length, time, electric current, temperature, amount and light intensity). Positions count from 1. Each named number takes one number for each input and returns one number. Set `single = TRUE` to compute in single precision.

A named number fails when an input breaks its listed rule, or the result overflows.

### reynolds

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The reynolds value (unit 1).

### reynolds_kinematic

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The reynolds kinematic value (unit 1).

### mach

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `c` (m/s): speed of sound; finite, greater than 0.

**Result:** The mach value (unit 1).

### froude

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The froude value (unit 1).

### euler

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

**Inputs:**

- `dp` (Pa): signed pressure difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The euler value (unit 1).

### strouhal

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

**Inputs:**

- `f` (Hz): frequency; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The strouhal value (unit 1).

### knudsen

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

**Inputs:**

- `lambda` (m): mean distance between molecular collisions; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The knudsen value (unit 1).

### weber

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The weber value (unit 1).

### capillary

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The capillary value (unit 1).

### bond

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

**Inputs:**

- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The bond value (unit 1).

### prandtl

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity; finite, greater than 0.

**Result:** The prandtl value (unit 1).

### nusselt

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the fluid; finite, greater than 0.

**Result:** The nusselt value (unit 1).

### biot

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the solid; finite, greater than 0.

**Result:** The biot value (unit 1).

### peclet

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The peclet value (unit 1).

### stanton

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.

**Result:** The stanton value (unit 1).

### fourier

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `t` (s): elapsed time; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The fourier value (unit 1).

### schmidt

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The schmidt value (unit 1).

### sherwood

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The sherwood value (unit 1).

### lewis

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The lewis value (unit 1).

### mass_peclet

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The mass peclet value (unit 1).

### grashof

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The grashof value (unit 1).

### rayleigh

**In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The rayleigh value (unit 1).

### richardson

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The richardson value (unit 1).

### eckert

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign, but not 0.

**Result:** The eckert value (unit 1).

### archimedes

**In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The archimedes value (unit 1).

### galilei

**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The galilei value (unit 1).

### morton

**In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The morton value (unit 1).

### ohnesorge

**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ohnesorge value (unit 1).

### dean

**In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `dc` (m): coil diameter; finite, greater than 0.

**Result:** The dean value (unit 1).

### rossby

**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The rossby value (unit 1).

### ekman

**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ekman value (unit 1).

### cauchy

**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `k_bulk` (Pa): bulk modulus; finite, greater than 0.

**Result:** The cauchy value (unit 1).

### stokes_number

**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

**Inputs:**

- `tau` (s): particle relaxation time; finite, 0 or greater.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The stokes number value (unit 1).

### hartmann

**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

**Inputs:**

- `b` (T): magnetic flux density; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma_e` (S/m): electrical conductivity; finite, 0 or greater.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The hartmann value (unit 1).

### jakob

**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): wall temperature minus saturation temperature; finite, any sign.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The jakob value (unit 1).

### stefan

**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign.
- `l_f` (J/kg): latent heat of melting; finite, greater than 0.

**Result:** The stefan value (unit 1).

### graetz

**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `x` (m): distance from the entrance; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The graetz value (unit 1).

### boiling

**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

**Inputs:**

- `q` (W/m²): heat flux at the surface; finite, 0 or greater.
- `mass_flux` (kg/(m² s)): mass flow per area; finite, greater than 0.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The boiling value (unit 1).

### damkohler

**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

**Inputs:**

- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The damkohler value (unit 1).

### thiele_modulus

**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

**Inputs:**

- `l` (m): characteristic length; finite, 0 or greater.
- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `d` (m²/s): effective diffusivity inside the material; finite, greater than 0.

**Result:** The thiele modulus value (unit 1).

### mass_stanton

**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The mass stanton value (unit 1).

### mass_biot

**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): diffusivity inside the solid; finite, greater than 0.

**Result:** The mass biot value (unit 1).

### dimension_product

**In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

**Inputs:** `a`, `b`: dimensions, each 7 exponents, in the order M L T I Theta N J.

**Result:** The dimension of the product.

### dimension_quotient

**In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

**Inputs:** `a`, `b`: dimensions, each 7 exponents, in the order M L T I Theta N J.

**Result:** The dimension of `a` divided by `b`.

### dimension_power

**In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

**Inputs:** `a`: a dimension (7 exponents, in the order M L T I Theta N J); `k`: a whole number.

**Result:** The dimension of `a` to the power `k`.

### Rational::new (R name: rational)

**In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

**Inputs:** `num`, `den`: whole numbers; `den` is not 0.

**Result:** The fraction in lowest terms, as text.

### Rational::checked_add (R name: rational_add)

**In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:** `a`, `b`: text such as `"-5/6"` or a whole number.

**Result:** The sum, as text.

### Rational::checked_sub (R name: rational_sub)

**In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:** `a`, `b`: text such as `"-5/6"` or a whole number.

**Result:** The difference, as text.

### Rational::checked_mul (R name: rational_mul)

**In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:** `a`, `b`: text such as `"-5/6"` or a whole number.

**Result:** The product, as text.

### Rational::checked_div (R name: rational_div)

**In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:** `a`, `b`: text such as `"-5/6"` or a whole number; `b` is not 0.

**Result:** The quotient, as text.

### Rational::checked_neg (R name: rational_neg)

**In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

**Inputs:** `a`: text such as `"-5/6"` or a whole number.

**Result:** The value with the other sign, as text.

### Echelon::new (R name: echelon_form)

**In plain words:** Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.

**Inputs:** `vars`: a list of dimensions, or a matrix with 7 columns, one row for each measurement (1 to 16).

**Result:** A list: `entries` (a matrix of fractions as text), `pivots` (column positions from 1) and `rank`.

### rank (R name: matrix_rank)

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

**Inputs:** `vars`: a list of dimensions, or a matrix with 7 columns, one row for each measurement (1 to 16).

**Result:** A whole number.

### product_dimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

**Inputs:** `vars`: a list of dimensions, or a matrix with 7 columns, one row for each measurement (1 to 16). `exponents`: one whole number for each row.

**Result:** A dimension: 7 exponents, in the order M L T I Theta N J.

### nullspace_basis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

**Inputs:** `vars`: a list of dimensions, or a matrix with 7 columns, one row for each measurement (1 to 16). `max_rows`: the largest number of answers, 16 if not given.

**Result:** A matrix: one row for each answer, one column for each measurement.

### default_repeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

**Inputs:** `vars`: a list of dimensions, or a matrix with 7 columns, one row for each measurement (1 to 16). `max_rows`: as above.

**Result:** Row positions, counted from 1.

### repeating_by_preference

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

**Inputs:** `vars`: a list of dimensions, or a matrix with 7 columns, one row for each measurement (1 to 16). `order`: row positions from 1, the preferred first. `max_rows`: as above.

**Result:** Row positions, counted from 1.

### is_repeating_set

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

**Inputs:** `vars`: a list of dimensions, or a matrix with 7 columns, one row for each measurement (1 to 16). `repeating`: row positions from 1.

**Result:** `TRUE` or `FALSE`.

### pi_groups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

**Inputs:** `vars`: a list of dimensions, or a matrix with 7 columns, one row for each measurement (1 to 16). `repeating`: row positions from 1. `max_rows`: as above.

**Result:** A matrix of powers as text: one row for each group, one column for each measurement.

### pi_value

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

**Inputs:** `group`: one row of powers from `pi_groups`. `values`: one number for each measurement, in any coherent unit. `single`: as above.

**Result:** One number (unit 1).

### prototype_value

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

**Inputs:** `group`: one row of powers. `model`, `prototype`: one number for each measurement. `unknown`: the position, from 1, of the value to find; its given value is ignored. `single`: as above.

**Result:** The missing full-size value, in the unit of the other values.

### format_dimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

**Inputs:** `d`: a dimension (7 exponents, in the order M L T I Theta N J). `max_chars`: the longest text accepted, 98 if not given.

**Result:** Text.

### parse_dimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

**Inputs:** `text`: the text of a dimension, as `format_dimension` writes it.

**Result:** A dimension: 7 exponents, in the order M L T I Theta N J.

### catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

**Inputs:** `index`: a position from 1 to `catalog_len()`.

**Result:** A list: `symbol`, `name`, `function`, `definition`, `denominator` and `factors`.

### find (R name: find_number)

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

**Inputs:** `symbol`: the symbol of a named number, as text.

**Result:** A list, as for `catalog`.

### Other calls

- `catalog_len()`: no inputs. The result is the count of named numbers.
- `library_version()`: no inputs. The result is the version of the C library, as text.

Not in this language: reynolds_u, reynolds_propagate, reynolds_kinematic_u, reynolds_kinematic_propagate, mach_u, mach_propagate, froude_u, froude_propagate, euler_u, euler_propagate, strouhal_u, strouhal_propagate, knudsen_u, knudsen_propagate, weber_u, weber_propagate, capillary_u, capillary_propagate, bond_u, bond_propagate, grashof_u, grashof_propagate, rayleigh_u, rayleigh_propagate, richardson_u, richardson_propagate, eckert_u, eckert_propagate, archimedes_u, archimedes_propagate, galilei_u, galilei_propagate, morton_u, morton_propagate, ohnesorge_u, ohnesorge_propagate, dean_u, dean_propagate, rossby_u, rossby_propagate, ekman_u, ekman_propagate, cauchy_u, cauchy_propagate, stokes_number_u, stokes_number_propagate, hartmann_u, hartmann_propagate, prandtl_u, prandtl_propagate, nusselt_u, nusselt_propagate, biot_u, biot_propagate, peclet_u, peclet_propagate, stanton_u, stanton_propagate, fourier_u, fourier_propagate, jakob_u, jakob_propagate, stefan_u, stefan_propagate, graetz_u, graetz_propagate, boiling_u, boiling_propagate, schmidt_u, schmidt_propagate, sherwood_u, sherwood_propagate, lewis_u, lewis_propagate, mass_peclet_u, mass_peclet_propagate, damkohler_u, damkohler_propagate, thiele_modulus_u, thiele_modulus_propagate, mass_stanton_u, mass_stanton_propagate, mass_biot_u, mass_biot_propagate

## Release notes

- 0.1.1: first version of the R package.

## Uncertain inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/numbers-with-an-uncertainty.md) has one worked example, warnings, unavailable outputs and correlated inputs.

Any measured argument of a named-number function may be an S3 object of class `uncertain` (read through
`$nominal`, `$std_dev` and the optional `$covariance(other)`; combined with the caller's `-`, `*` and `+`).
The result is a `ricemath_uncertain_result` with `value` (nominal plus the C gradient applied to the
centered inputs), `std_dev` and `unavailable` (field names mapped to reasons). A near limit signals a
`near_limit` warning with the input name in `$input`. A bad deviation raises `ricemath_bad_std_dev`; a jump of
the only output raises `ricemath_unavailable`. An uncertain element in `pi_value` or `prototype_value`
arrays raises `ricemath_type_error`. Plain numbers take the unchanged path.

Plain and measured calls, side by side (`speed` is an `uncertain` object with nominal 1.5):

```r
plain <- reynolds(998.2, 1.5, 0.05, 0.001002)
measured <- reynolds(998.2, speed, 0.05, 0.001002)
```

Plain calls do not change: a call with plain numbers gives the same type and the same bits as before.

## Technical notes

- The source folder is https://github.com/ricemath/ricemath-dimensional/tree/main/r .
- The package calls the C library with `.Call`.
- To run the tests from the repository root: `sh r/tools/run_tests.sh`. They need the testthat package.
- Licence: MIT OR Apache-2.0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
