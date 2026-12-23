# ricemath-dimensional
**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you compare measurements in a calculation.
For example, you can compare flow in a small test pipe with flow in a larger pipe.

**What you can do with it:**

- Compare flow in a test pipe with flow in a full-size pipe: [reynolds](#reynolds) and [prototype_value](#prototype_value).
- Compare how well a fluid carries heat away from a surface: [nusselt](#nusselt) and [prandtl](#prandtl).
- Find combinations of measurements whose <abbr title="Units give the scale of a measurement, such as metres or seconds.">units</abbr> cancel: [pi_groups](#pi_groups).
- Check that your chosen measurements are <abbr title="Independent measurements have dimension columns that cannot be made from the other chosen columns.">independent</abbr>: [rank](#rank).
- Calculate the value of a combination that you chose: [pi_value](#pi_value).
- Read and write the kind of a measurement as text: [parse_dimension](#parse_dimension) and [format_dimension](#format_dimension).

**Who uses it:**

- A pipeline engineer checks that a small test rig behaves like the real pipe.
- A naval architect tests a ship model in a tank and wants to know the speed that matches the full-size ship.
- A chemical engineer compares how fast a substance moves through a liquid at two sizes of vessel.
- A teacher shows students why two flows with the same <abbr title="A dimensionless number has units that cancel.">dimensionless number</abbr> behave alike.

**Main topics:**

- **Flow** ([fluid dynamics](https://en.wikipedia.org/wiki/Fluid_dynamics)): numbers for how a fluid moves and how it resists moving. See [Flow](#flow).
- **Forces and motion** ([dimensionless numbers in fluid mechanics](https://en.wikipedia.org/wiki/Dimensionless_numbers_in_fluid_mechanics)): numbers that compare one force with another. See [Forces and motion](#forces-and-motion).
- **Substance transfer and reaction** ([mass transfer](https://en.wikipedia.org/wiki/Mass_transfer)): numbers for how a substance spreads and reacts. See [Substance transfer and reaction](#substance-transfer-and-reaction).
- **Heat transfer** ([heat transfer](https://en.wikipedia.org/wiki/Heat_transfer)): numbers for how heat moves into or out of a fluid. See [Heat transfer](#heat-transfer).
- **Motion caused by heating** ([natural convection](https://en.wikipedia.org/wiki/Natural_convection)): numbers for flow that heat itself drives. See [Motion caused by heating](#motion-caused-by-heating).
- **Dimensions** ([dimensional analysis](https://en.wikipedia.org/wiki/Dimensional_analysis)): a record of the kind of a measurement. See [Dimensions](#dimensions).
- **Exact fractions** ([rational numbers](https://en.wikipedia.org/wiki/Rational_number)): fractions that stay exact in a calculation. See [Exact fractions](#exact-fractions).
- **Matrices and groups** ([Buckingham pi theorem](https://en.wikipedia.org/wiki/Buckingham_%CF%80_theorem)): tools that build groups whose units cancel. See [Matrices and groups](#matrices-and-groups).
- **Dimension text and definitions** ([International System of Units](https://en.wikipedia.org/wiki/International_System_of_Units)): text forms and a list of named numbers. See [Dimension text and definitions](#dimension-text-and-definitions).
- **Float operations** ([floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic)): safe arithmetic on decimal numbers. See [Float operations](#float-operations).

**Worked example:** A test pipe carries water with <abbr title="Density is mass per volume.">density</abbr> 1000 kg/m³ at 2 m/s.
The pipe is 0.05 m wide and the dynamic <abbr title="Viscosity measures resistance to flow.">viscosity</abbr> is 0.001 Pa s.
[reynolds](#reynolds) gives 1000 × 2 × 0.05 / 0.001 = 100000, with unit 1.
These numbers are test numbers, not property data.

![Four measurements go into reynolds and give 100000, unit 1.](../images/worked-example-reynolds.svg)

## Words to know

- **Dimension:** the kind of measurement, such as length or time. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Dimensional_analysis).
- **Unit:** the scale for a measurement, such as a metre or a second. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Unit_of_measurement).
- **SI:** the measurement system that uses kilograms, metres, seconds, amperes, kelvins, moles and candelas. Read more: [Wikipedia](https://en.wikipedia.org/wiki/International_System_of_Units).
- **Coherent units:** units that fit together without extra scale factors, such as metres, seconds and metres per second. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Coherence_(units_of_measurement)).
- **Dimensionless number:** a number whose units cancel, also called unit 1. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Dimensionless_quantity).
- **Exponent or power:** a number that says how many times to multiply a factor, or divide by it if negative. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Exponentiation).
- **Rational number:** an exact fraction of two whole numbers. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Rational_number).
- **Numerator:** the top number in a fraction. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Fraction).
- **Denominator:** the bottom number in a fraction. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Fraction).
- **Matrix:** a table with rows and columns. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Matrix_(mathematics)).
- **Rank:** the count of independent columns in a matrix. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Rank_(linear_algebra)).
- **Independent:** a column that cannot be made from the other chosen columns. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Linear_independence).
- **Pivot:** a leading entry used to reduce a matrix. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Pivot_element).
- **Echelon form:** a reduced matrix that shows which columns are independent. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Row_echelon_form).
- **Nullspace basis:** independent lists of powers whose products have no units. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Kernel_(linear_algebra)).
- **Pi group:** a product of measured values raised to powers whose units cancel. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Buckingham_%CF%80_theorem).
- **Repeating variables:** measurements chosen to cancel the units of the other measurements in each pi group. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Buckingham_%CF%80_theorem).
- **Index:** a position in a list, with the first position numbered zero. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Zero-based_numbering).
- **Slice:** a view of a list that the caller supplies. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Array_slicing).
- **Buffer:** space that the caller supplies for output. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Data_buffer).
- **Finite:** a number that is neither infinity nor NaN, the marker for an undefined number. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
- **Float:** a number type with a limited range and precision, here `f32` or `f64`. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
- **Overflow:** a result outside the range of its number type. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Arithmetic_overflow).
- **Scaled arithmetic:** calculation that keeps a size factor separate to avoid intermediate overflow. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
- **Density:** mass per volume. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Density).
- **Viscosity:** resistance to flow; dynamic viscosity measures this resistance, and kinematic viscosity divides it by density. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Viscosity).
- **Diffusion:** spreading caused by small random motions. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Diffusion).
- **Diffusivity:** a measure of how fast heat, motion or a substance spreads. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Diffusion).
- **Inertia:** the tendency of moving matter to keep moving. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Inertia).
- **Buoyancy:** the force caused by a density difference in a gravity field. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Buoyancy).
- **Surface tension:** the force that resists stretching a liquid surface. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Surface_tension).
- **Conduction:** heat transfer through material without bulk movement. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Thermal_conduction).
- **Convection:** heat transfer between a surface and a moving fluid. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Convection).
- **Transfer coefficient:** a measure of how easily heat or a substance crosses a boundary. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Heat_transfer_coefficient).
- **Specific heat capacity:** heat needed per unit mass for a unit temperature rise. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Specific_heat_capacity).
- **Thermal conductivity:** a measure of how easily a material conducts heat. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Thermal_conductivity).
- **Thermal expansion coefficient:** fractional volume change per unit temperature rise. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Thermal_expansion).
- **Latent heat:** energy per unit mass needed for a change of phase. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Latent_heat).
- **Coriolis parameter:** a measure of how rotation turns a moving flow. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Coriolis_force).
- **Bulk modulus:** a measure of resistance to compression. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Bulk_modulus).
- **Magnetic flux density:** a measure of magnetic field strength. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Magnetic_field).
- **Electrical conductivity:** a measure of how easily electric current flows. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Electrical_resistivity_and_conductivity).
- **Particle relaxation time:** the time scale on which a particle adjusts its speed to the flow. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Stokes_number).
- **First-order reaction:** a reaction whose rate is proportional to the amount present. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Rate_equation).
- **Whole-number storage:** `i32` holds -2147483648 to 2147483647, and `i64` holds -9223372036854775808 to 9223372036854775807. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Integer_(computer_science)).
- **Position storage:** `usize` holds nonnegative positions up to the largest address-sized integer on the target. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Integer_(computer_science)).
- **Primitive integer vector:** a list of whole-number powers with no common divisor greater than one. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Coprime_integers).
- **Heat flux:** heat flow per unit surface area. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Heat_flux).
- **Vaporization:** a change from liquid to gas; condensation is the reverse change. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Vaporization).
- **UTF-8:** the byte encoding used here for text, including the temperature symbol Θ. Read more: [Wikipedia](https://en.wikipedia.org/wiki/UTF-8).

## How the parts fit together

- **Groups:** the ten sections above, from Flow to Float operations, hold one function for each named number or tool.
- **Named numbers:** each function in Flow, Forces and motion, Substance transfer and reaction, Heat transfer and Motion caused by heating takes measurements in one coherent set of units and gives one number with unit 1.
- **Call order:** write each measurement as a dimension with [parse_dimension](#parse_dimension), check independence with [rank](#rank), build groups with [pi_groups](#pi_groups), then evaluate them with [pi_value](#pi_value) or use them to solve for a full-size measurement with [prototype_value](#prototype_value).
- **Outputs used as inputs:** [pi_groups](#pi_groups) writes the rational powers that [pi_value](#pi_value) and [prototype_value](#prototype_value) read as `group`. Both also need measured values in the same variable order. The full-size calculation additionally needs the model values, the known full-size values and the index of the unknown value.
- **Dimensions as inputs:** [Dimension::product](#dimensionproduct) and [product_dimension](#product_dimension) give a dimension that [format_dimension](#format_dimension) can write as text.
- **Alternatives:** use [reynolds](#reynolds) with dynamic viscosity and [reynolds_kinematic](#reynolds_kinematic) with kinematic viscosity; use a named function when the number is known and [pi_groups](#pi_groups) when it is not.

![Boxes from dimension text through dimensions and matrices to pi groups, a group value and a full-size value.](../images/function-groups-call-order.svg)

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

## Dimensions

### Dimension::new

**In plain words:** Records which kinds of measurement a quantity contains. Use it to describe a quantity before you combine it with others.

**Inputs:**

- `m`, `l`, `t`, `i`, `theta`, `n`, `j` (unit 1): powers of mass, length, time, current, temperature, amount of substance and luminous intensity; each accepts every `i32` value.

**Result:** A dimension with these seven powers.

**It fails when:** Never.

**Method:** Stores the seven integer exponents in order.

### Dimension::is_dimensionless

**In plain words:** Checks whether all measurement kinds cancel. Use it to check the dimension of a ratio or product.

**Inputs:**

- `self` (unit 1): any dimension, with every `i32` exponent allowed.

**Result:** True if every exponent is zero; false otherwise.

**It fails when:** Never.

**Method:** Tests each exponent for zero.

### Dimension::product

**In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

**Inputs:**

- `self`, `other` (unit 1): dimensions; each exponent accepts every `i32` value.

**Result:** The resulting dimension.

**It fails when:** An output exponent is outside the `i32` range.

**Method:** It adds corresponding exponents with checked integer arithmetic.

### Dimension::quotient

**In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

**Inputs:**

- `self`, `other` (unit 1): dimensions; each exponent accepts every `i32` value.

**Result:** The resulting dimension.

**It fails when:** An output exponent is outside the `i32` range.

**Method:** It subtracts corresponding exponents with checked integer arithmetic.

### Dimension::power

**In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

**Inputs:**

- `self` (unit 1): any dimension.
- `k` (unit 1): the power; every `i32` value is allowed.

**Result:** The resulting dimension.

**It fails when:** An output exponent is outside the `i32` range.

**Method:** Multiplies each exponent by the given integer with checked arithmetic.

## Exact fractions

### Rational::from_int

**In plain words:** Stores a whole number as an exact fraction. Use it when a later calculation needs fractions.

**Inputs:**

- `n` (unit 1): every `i64` value.

**Result:** The fraction with numerator `n` and denominator 1.

**It fails when:** Never.

**Method:** Stores the integer over one.

### Rational::new

**In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

**Inputs:**

- `num` (unit 1): numerator; every `i64` value.
- `den` (unit 1): denominator; every nonzero `i64` value.

**Result:** A reduced fraction with a positive denominator.

**It fails when:** The denominator is zero, or a reduced numerator or positive denominator does not fit in `i64`.

**Method:** Divides by the greatest common divisor and makes the denominator positive.

### Rational::numer

**In plain words:** Reads the top number of an exact fraction. Use it to inspect or print the fraction.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** The signed numerator (`i64`, unit 1).

**It fails when:** Never.

**Method:** Reads or tests the stored reduced numerator or denominator.

### Rational::denom

**In plain words:** Reads the bottom number of an exact fraction. Use it to inspect or print the fraction.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** The positive denominator (`i64`, unit 1).

**It fails when:** Never.

**Method:** Reads or tests the stored reduced numerator or denominator.

### Rational::is_zero

**In plain words:** Checks whether an exact fraction is zero. Use it before division or when testing a result.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** True if the numerator is zero; false otherwise.

**It fails when:** Never.

**Method:** Reads or tests the stored reduced numerator or denominator.

### Rational::is_integer

**In plain words:** Checks whether an exact fraction is a whole number. Use it before treating a fraction as an integer.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** True if the denominator is one; false otherwise.

**It fails when:** Never.

**Method:** Reads or tests the stored reduced numerator or denominator.

### Rational::checked_add

**In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.
- `other` (unit 1): any `Rational` value.

**Result:** The exact sum of `self` and `other` (unit 1).

**It fails when:** the reduced result does not fit in `i64`.

**Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### Rational::checked_sub

**In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.
- `other` (unit 1): any `Rational` value.

**Result:** The exact difference, `self` minus `other` (unit 1).

**It fails when:** the reduced result does not fit in `i64`.

**Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### Rational::checked_mul

**In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.
- `other` (unit 1): any `Rational` value.

**Result:** The exact product of `self` and `other` (unit 1).

**It fails when:** the reduced result does not fit in `i64`.

**Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### Rational::checked_div

**In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.
- `other` (unit 1): any `Rational` value; must be nonzero.

**Result:** The exact quotient, `self` divided by `other` (unit 1).

**It fails when:** The divisor is zero, or the reduced result does not fit in `i64`.

**Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### Rational::checked_neg

**In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** The fraction with the opposite sign (unit 1).

**It fails when:** The numerator is `i64::MIN`.

**Method:** Negates the numerator in wider integer arithmetic and reduces the result.

## Matrices and groups

### Echelon::new

**In plain words:** Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.

**Result:** An exact reduced matrix with seven rows. 

**It fails when:** The variable list breaks its listed limits.

**Method:** Uses exact rational row reduction.

### rank

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.

**Result:** The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.

**It fails when:** The variable list breaks its listed limits.

**Method:** Uses exact rational row reduction.

### Echelon::rank

**In plain words:** Counts the independent columns in a reduced table. Use it after you have built the table.

**Inputs:**

- `self` (unit 1): any matrix made by `Echelon::new`.

**Result:** The rank (unit 1), from 0 to 7.

**It fails when:** Never.

**Method:** Reads the stored matrix metadata.

### Echelon::variables

**In plain words:** Counts all input measurements in a reduced table. Use it to know how many columns you can read.

**Inputs:**

- `self` (unit 1): any matrix made by `Echelon::new`.

**Result:** The column count (unit 1), from 1 to 16.

**It fails when:** Never.

**Method:** Reads the stored matrix metadata.

### Echelon::pivots

**In plain words:** Shows which input measurements supply independent information. Use their positions to choose repeating variables.

**Inputs:**

- `self` (unit 1): any matrix made by `Echelon::new`.

**Result:** A borrowed list of rank column indices (unit 1), in increasing order.

**It fails when:** Never.

**Method:** Reads the stored matrix metadata.

### Echelon::entry

**In plain words:** Reads one exact value from a reduced table. Use it to inspect a relationship between measurements.

**Inputs:**

- `self` (unit 1): any reduced matrix.
- `row`, `column` (unit 1): any `usize` indices; active rows are 0 to 6 and active columns are 0 to the variable count minus 1.

**Result:** The exact fraction at that position (unit 1); zero outside the stored table of 7 rows and 16 columns.

**It fails when:** Never.

**Method:** Reads the stored entry with bounds checks.

### product_dimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `exponents` (unit 1): one `i64` power for each variable; every `i64` value is allowed.

**Result:** The dimension of the product.

**It fails when:** The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`.

**Method:** Sums the weighted dimension exponents in wider integer arithmetic.

### nullspace_basis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): output rows of 16 `i64` entries; at least variable count minus rank rows.

**Result:** The number of rows written; each row holds integer powers, with unused entries zero and later rows unchanged.

**It fails when:** The variables are invalid, output space is short, or an exact result exceeds its integer range.

**Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.

### default_repeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; the first independent variable indices, in input order; later entries are unchanged.

**It fails when:** The variables are invalid or output space is short.

**Method:** Uses exact rational row reduction.

### repeating_by_preference

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `order` (unit 1): every variable index exactly once, in preference order.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; independent variable indices in preference order, with later entries unchanged.

**It fails when:** The variables are invalid, order is not a permutation, or output space is short.

**Method:** Uses exact rational row reduction.

### is_repeating_set

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): distinct indices, each less than the variable count.

**Result:** True for an independent set of rank variables; false for dependent sets or a wrong count.

**It fails when:** The variables are invalid or an index is repeated or outside the variable list.

**Method:** Uses exact rational row reduction.

### pi_groups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): rank distinct valid variable indices; their dimensions must be independent.
- `out` (unit 1): rows of 16 rational powers; at least variable count minus rank rows.

**Result:** The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and later rows unchanged.

**It fails when:** The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range.

**Method:** Uses exact rational row reduction.

### pi_value

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

**Inputs:**

- `group` (unit 1): 1 to 16 rational powers; reduced denominators 1 or 2, with powers from -16 to 16.
- `values` (coherent units matching the group): one finite, positive value for each power.

**Result:** The group value (unit 1 for powers that cancel the input dimensions).

**It fails when:** The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows.

**Method:** Uses scaled products and a square root for half-integer powers.

### prototype_value

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

**Inputs:**

- `group` (unit 1): 1 to 16 rational powers; reduced denominators 1 or 2, with powers from -16 to 16.
- `model` (coherent units): one finite, positive measurement per power.
- `prototype` (same coherent units): one finite, positive measurement per power, including a positive placeholder at the unknown position.
- `unknown` (unit 1): a valid group index whose power is 1 or -1.

**Result:** The unknown prototype measurement, in the same unit as that model entry.

**It fails when:** The group, model, prototype or unknown breaks its listed rules, or the result overflows.

**Method:** Solves the equal group values with scaled products and a square root.

## Dimension text and definitions

### format_dimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

**Inputs:**

- `d` (unit 1): any dimension with `i32` exponents.
- `buf` (bytes): a writable buffer large enough for the complete UTF-8 text.

**Result:** Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.

**It fails when:** The buffer is too short.

**Method:** Writes nonzero powers in base-quantity order.

### parse_dimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

**Inputs:**

- `text` (no physical units): `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^`; `Theta` also means `Θ`; separators are spaces, `*` or `·`.

**Result:** The parsed dimension; repeated symbols have their powers added.

**It fails when:** The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`.

**Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.

### catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

**Inputs:**

- None.

**Result:** A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms.

**It fails when:** Never.

**Method:** Returns a fixed table of definitions.

### find

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

**Inputs:**

- `symbol` (text, no physical units): an exact catalog symbol such as `Re`; case and spaces matter.

**Result:** A borrowed definition with its name, calculation function and factors.

**It fails when:** The symbol is not in the catalog.

**Method:** Searches the fixed table for an exact symbol match.

## Float operations

These methods belong to `Float`, the shared interface for `f32` and `f64`.
They return values directly, including infinity or NaN where stated.
They do not return `Error`.

### Float::from_f64

**In plain words:** Changes a number to the float type you chose. Use it in code that supports both float types.

**Inputs:**

- `v` (same units as output): any `f64` value, including infinity and NaN.

**Result:** The nearest representable value; narrowing can round, overflow to infinity or underflow to zero.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Uses the native conversion with round-to-nearest, ties-to-even.

### Float::to_f64

**In plain words:** Reads a float as a wider number. Use it when you need an exact conversion to `f64`.

**Inputs:**

- `self` (same units as output): any supported float.

**Result:** The value as `f64`; finite values convert exactly.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Converts to the wider type or returns the original `f64`.

### Float::abs

**In plain words:** Removes the sign from a number. Use it when only the size matters.

**Inputs:**

- `self` (same units as output): any supported float.

**Result:** The absolute value; negative zero becomes positive zero and NaN remains NaN.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Clears the sign bit.

### Float::sqrt

**In plain words:** Finds a number whose square matches the input. Use it when a calculation needs a square root.

**Inputs:**

- `self` (squared output units): any supported float; negative finite inputs give NaN.

**Result:** The square root, including NaN for negative inputs other than negative zero.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Calls the square-root function in `libm`.

### Float::frexp

**In plain words:** Separates a number into a small fraction and a power of two. Use it to calculate with very large or small numbers.

**Inputs:**

- `self` (same units as the fraction): any supported float.

**Result:** A fraction and integer exponent with value = fraction × 2^exponent; finite nonzero fractions have absolute value from 0.5 inclusive to 1 exclusive; zero gives (0, 0).

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Calls the exact binary split in `libm`.

### Float::ldexp

**In plain words:** Changes the size of a number by a power of two. Use it to restore a value after a scaled calculation.

**Inputs:**

- `self` (same units as output): any supported float.
- `e` (unit 1): every `i32` exponent.

**Result:** The value multiplied by 2^e; overflow can give infinity and tiny results can round.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Calls binary scaling in `libm`.

### Float::is_finite

**In plain words:** Checks whether a float is an ordinary bounded number. Use it before a calculation that cannot accept infinity or an undefined value.

**Inputs:**

- `self` (any units): any supported float.

**Result:** False for infinity or NaN; true otherwise.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Tests the float classification.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
