# ricemath-dimensional
**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you compare measurements in a calculation.
It finds combinations that give the same answer when you change the units.
For example, you can compare flow in a small test pipe with flow in a larger pipe.
You supply measurements such as speed, pipe width and the fluid's resistance to flow.
The library gives you numbers that help you compare the two flows.
Engineers, scientists and students can use it in their own programs.

## Words to know

- **Dimension:** the kind of measurement, such as length or time.
- **Unit:** the scale for a measurement, such as a metre or a second.
- **SI:** the measurement system that uses kilograms, metres, seconds, amperes, kelvins, moles and candelas.
- **Coherent units:** units that fit together without extra scale factors, such as metres, seconds and metres per second.
- **Dimensionless number:** a number whose units cancel, also called unit 1.
- **Exponent or power:** a number that says how many times to multiply a factor, or divide by it if negative.
- **Rational number:** an exact fraction of two whole numbers.
- **Numerator:** the top number in a fraction.
- **Denominator:** the bottom number in a fraction.
- **Matrix:** a table with rows and columns.
- **Rank:** the count of independent columns in a matrix.
- **Independent:** a column that cannot be made from the other chosen columns.
- **Pivot:** a leading entry used to reduce a matrix.
- **Echelon form:** a reduced matrix that shows which columns are independent.
- **Nullspace basis:** independent lists of powers whose products have no units.
- **Pi group:** a product of measured values raised to powers whose units cancel.
- **Repeating variables:** measurements chosen to cancel the units of the other measurements in each pi group.
- **Index:** a position in a list, with the first position numbered zero.
- **Slice:** a view of a list that the caller supplies.
- **Buffer:** space that the caller supplies for output.
- **Finite:** a number that is neither infinity nor NaN, the marker for an undefined number.
- **Float:** a number type with a limited range and precision, here `f32` or `f64`.
- **Overflow:** a result outside the range of its number type.
- **Scaled arithmetic:** calculation that keeps a size factor separate to avoid intermediate overflow.
- **Density:** mass per volume.
- **Viscosity:** resistance to flow; dynamic viscosity measures this resistance, and kinematic viscosity divides it by density.
- **Diffusion:** spreading caused by small random motions.
- **Diffusivity:** a measure of how fast heat, motion or a substance spreads.
- **Inertia:** the tendency of moving matter to keep moving.
- **Buoyancy:** the force caused by a density difference in a gravity field.
- **Surface tension:** the force that resists stretching a liquid surface.
- **Conduction:** heat transfer through material without bulk movement.
- **Convection:** heat transfer between a surface and a moving fluid.
- **Transfer coefficient:** a measure of how easily heat or a substance crosses a boundary.
- **Specific heat capacity:** heat needed per unit mass for a unit temperature rise.
- **Thermal conductivity:** a measure of how easily a material conducts heat.
- **Thermal expansion coefficient:** fractional volume change per unit temperature rise.
- **Latent heat:** energy per unit mass needed for a change of phase.
- **Coriolis parameter:** a measure of how rotation turns a moving flow.
- **Bulk modulus:** a measure of resistance to compression.
- **Magnetic flux density:** a measure of magnetic field strength.
- **Electrical conductivity:** a measure of how easily electric current flows.
- **Particle relaxation time:** the time scale on which a particle adjusts its speed to the flow.
- **First-order reaction:** a reaction whose rate is proportional to the amount present.
- **UTF-8:** the byte encoding used here for text, including the temperature symbol Θ.

Use one coherent set of units for all measured inputs.
The input lists below give SI units as examples.
The library supplies no measured properties and does not convert units.
All named-number inputs must be finite in the chosen float type.
A named-number result has unit 1.
An invalid input gives `Error::InvalidInput`, with its name and cause.
Checks follow the argument order.
A result that is too large gives `Error::NoValue`.
A very small float result can round to zero.

## Flow

### reynolds

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The reynolds value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### reynolds_kinematic

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The reynolds kinematic value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### mach

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `c` (m/s): speed of sound; finite, greater than 0.

**Result:** The mach value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### froude

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The froude value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

### euler

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

**Inputs:**

- `dp` (Pa): signed pressure difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The euler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

## Forces and motion

### strouhal

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

**Inputs:**

- `f` (Hz): frequency; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The strouhal value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### knudsen

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

**Inputs:**

- `lambda` (m): mean distance between molecular collisions; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The knudsen value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### weber

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The weber value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### capillary

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The capillary value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### bond

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

**Inputs:**

- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The bond value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### archimedes

**In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The archimedes value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### galilei

**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The galilei value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### morton

**In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The morton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### ohnesorge

**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ohnesorge value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

### dean

**In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `dc` (m): coil diameter; finite, greater than 0.

**Result:** The dean value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

### rossby

**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The rossby value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### ekman

**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ekman value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### cauchy

**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `k_bulk` (Pa): bulk modulus; finite, greater than 0.

**Result:** The cauchy value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### stokes_number

**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

**Inputs:**

- `tau` (s): particle relaxation time; finite, 0 or greater.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The stokes number value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### hartmann

**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

**Inputs:**

- `b` (T): magnetic flux density; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma_e` (S/m): electrical conductivity; finite, 0 or greater.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The hartmann value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

## Substance transfer and reaction

### schmidt

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The schmidt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### sherwood

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The sherwood value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### lewis

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The lewis value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### mass_peclet

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The mass peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### damkohler

**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

**Inputs:**

- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The damkohler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### thiele_modulus

**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

**Inputs:**

- `l` (m): characteristic length; finite, 0 or greater.
- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `d` (m²/s): effective diffusivity inside the material; finite, greater than 0.

**Result:** The thiele modulus value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

### mass_stanton

**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The mass stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### mass_biot

**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): diffusivity inside the solid; finite, greater than 0.

**Result:** The mass biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

## Heat transfer

### prandtl

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity; finite, greater than 0.

**Result:** The prandtl value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### nusselt

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the fluid; finite, greater than 0.

**Result:** The nusselt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### biot

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the solid; finite, greater than 0.

**Result:** The biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### peclet

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### stanton

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.

**Result:** The stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### fourier

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `t` (s): elapsed time; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The fourier value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### jakob

**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): wall temperature minus saturation temperature; finite, any sign.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The jakob value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### stefan

**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign.
- `l_f` (J/kg): latent heat of melting; finite, greater than 0.

**Result:** The stefan value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### graetz

**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `x` (m): distance from the entrance; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The graetz value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### boiling

**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

**Inputs:**

- `q` (W/m²): heat flux at the surface; finite, 0 or greater.
- `mass_flux` (kg/(m² s)): mass flow per area; finite, greater than 0.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The boiling value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

## Motion caused by heating

### grashof

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The grashof value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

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

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### richardson

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The richardson value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

### eckert

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign, but not 0.

**Result:** The eckert value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

