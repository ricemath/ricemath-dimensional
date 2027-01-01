# ricemath-dimensional
**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dimensional/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dimensional/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dimensional/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dimensional/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dimensional/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dimensional/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dimensional/blob/main/cobol/README.md)

For Office.js names and engine limitations, see the [Excel coverage notes](../../excel/README.md).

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

Each numeric function has four input forms: `name` takes `f64`, `name_f32` takes `f32` and rounds one time, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. For example, `mach(1.0, 2.0)` returns `0.5`, and `mach_ratio(1, 2)` returns the exact fraction `1/2`. Ratio results are exact when the function's formula is exact; a square root rounds. A 64-bit integer that `f64` cannot hold exactly is an error. See `docs/number-forms.tsv` for the complete list.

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

- **Gauss–Jordan elimination:** A method that makes each leading matrix entry one and clears its column using row operations. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Gaussian_elimination).
- **Greatest common divisor:** The largest positive whole number that divides each of two whole numbers. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Greatest_common_divisor).
- **Least common multiple:** The smallest positive whole number divisible by each of the given positive whole numbers. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Least_common_multiple).
- **Mantissa:** The small fraction kept separate from a power-of-two scale in the calculations here. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Significand).
- **Half-integer:** A whole number divided by two, such as three halves. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Half-integer).
- **Underflow:** A result so small that its float representation loses precision or rounds to zero. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Arithmetic_underflow).
- **Rounding:** Choosing a representable value near an exact result. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Rounding).
- **Square root:** A number whose square gives the input. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Square_root).
- **Linear search:** A lookup that checks list entries one after another. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Linear_search).
- **Token:** One piece of text that a parser reads as a symbol or value. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Lexical_analysis).
- **Sign bit:** The binary digit that records whether a float has a negative sign. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Sign_bit).
- **Free column:** A matrix column without a pivot, whose variable can be chosen before solving for the pivot variables. Read more: [Wikipedia](https://en.wikipedia.org/wiki/System_of_linear_equations).
- **Viscous stress:** Force per area caused by resistance to flow. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Viscosity).
- **Momentum:** Mass times velocity, which describes the amount and direction of motion. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Momentum).
- **Phase change:** A change between states of matter, such as melting or vaporization. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Phase_transition).
- **Mass flux:** Mass passing through a unit area per unit time. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Mass_flux).
- **NaN:** The float marker for a result that is not a number. Read more: [Wikipedia](https://en.wikipedia.org/wiki/NaN).
- **Infinity:** The float marker for a magnitude beyond all finite values. Read more: [Wikipedia](https://en.wikipedia.org/wiki/IEEE_754).
- **Borrowed data:** Data read through a reference while its owner keeps the original storage. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Reference_(computer_science)).
- **Checked arithmetic:** Calculation that reports an error if a result cannot fit in its number type. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Integer_overflow).

- **Axial distance:** Distance measured along the length of a passage. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Coordinate_system).
- **Characteristic length:** A length chosen to represent the size of the object or passage being compared. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Characteristic_length).
- **Frequency:** The number of repeated cycles per unit time. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Frequency).
- **Stress:** Force per unit area. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Stress_(mechanics)).
- **Permutation:** An ordering that uses every item in a list exactly once. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Permutation).
- **Metadata:** Stored information about a table, such as its width and pivot count. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Metadata).
- **Binary:** A representation that uses base two. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Binary_number).
- **Round-to-nearest, ties-to-even:** Rounding to the closest representable number and choosing an even final binary digit when two are equally close. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Rounding).
- **Substance amount:** A count of elementary particles expressed in moles. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Amount_of_substance).
- **Luminous intensity:** Light power in a given direction weighted for human vision. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Luminous_intensity).
- **Fusion:** The change from a solid to a liquid, also called melting. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Melting).
- **Rate constant:** The factor that relates reaction speed to the amount present in a reaction law. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Reaction_rate_constant).
- **Numerical range:** The smallest and largest values a number type can represent. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Floating-point_arithmetic).

- **Wide whole-number storage:** `i128` stores signed whole numbers using 128 bits for intermediate calculations. Read more: [Wikipedia](https://en.wikipedia.org/wiki/Integer_(computer_science)).
- **Derived SI symbols:** `Hz` means cycles per second, `N` means newtons of force, `Pa` means newtons per square metre, and `W` means joules per second. Read more: [Wikipedia](https://en.wikipedia.org/wiki/International_System_of_Units).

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

**More detail:** A larger value means motion carries more momentum relative to viscous spreading. Multiply density, speed and length, then divide by dynamic viscosity: `rho * v * l / mu`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [reynolds_kinematic](#reynolds_kinematic) instead when viscosity is already divided by density.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The reynolds value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `reynolds_u` takes one measured number per input, in the order above; `reynolds_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): rho > 0; v >= 0; l > 0; mu > 0. No formula corner and no jump: every output stays available.

### reynolds_kinematic

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

**More detail:** The result is the same Reynolds comparison expressed with kinematic viscosity. Multiply speed by length, then divide by kinematic viscosity: `v * l / nu`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [reynolds](#reynolds) instead when you have density and dynamic viscosity.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The reynolds kinematic value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `reynolds_kinematic_u` takes one measured number per input, in the order above; `reynolds_kinematic_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): v >= 0; l > 0; nu > 0. No formula corner and no jump: every output stays available.

### mach

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

**More detail:** The result tells how many local sound speeds fit into the flow speed. Divide flow speed by sound speed: `v / c`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [cauchy](#cauchy) when pressure-induced compression is expressed through a bulk modulus.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `c` (m/s): speed of sound; finite, greater than 0.

**Result:** The mach value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `mach_u` takes one measured number per input, in the order above; `mach_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): v >= 0; c > 0. No formula corner and no jump: every output stays available.

### froude

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

**More detail:** The result compares flow speed with the speed scale set by gravity and length. Divide speed by the square root of gravity times length: `v / sqrt(g * l)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic), then takes a [square root](https://en.wikipedia.org/wiki/Square_root) before restoring the scale. The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [prototype_value](#prototype_value) with matching Froude group powers to find a corresponding model or full-size speed.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The froude value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `froude_u` takes one measured number per input, in the order above; `froude_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): v >= 0; g > 0; l > 0. No formula corner and no jump: every output stays available.

### euler

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

**More detail:** The signed result compares a pressure difference with the flow's density times squared speed. Divide the pressure difference by density and by speed twice: `dp / (rho * v^2)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [reynolds](#reynolds) alongside this pressure comparison to describe viscous effects.

**Inputs:**

- `dp` (Pa): signed pressure difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The euler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `euler_u` takes one measured number per input, in the order above; `euler_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): dp any sign; rho > 0; v > 0. No formula corner and no jump: every output stays available.

## Forces and motion

### strouhal

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

**More detail:** The result counts cycles of a repeated motion during the time flow takes to pass the chosen length. Multiply frequency by length, then divide by speed: `f * l / v`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [reynolds](#reynolds) to compare the flow conditions that accompany this repeated motion.

**Inputs:**

- `f` (Hz): frequency; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The strouhal value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `strouhal_u` takes one measured number per input, in the order above; `strouhal_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): f >= 0; l > 0; v > 0. No formula corner and no jump: every output stays available.

### knudsen

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

**More detail:** The result gives the collision travel distance as a fraction of the passage length. Divide the mean distance between collisions by the passage length: `lambda / l`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [reynolds](#reynolds) for a separate comparison of flow motion and viscosity.

**Inputs:**

- `lambda` (m): mean distance between molecular collisions; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The knudsen value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `knudsen_u` takes one measured number per input, in the order above; `knudsen_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): lambda > 0; l > 0. No formula corner and no jump: every output stays available.

### weber

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

**More detail:** The result compares inertia with surface tension on the chosen length scale. Multiply density, squared speed and length, then divide by surface tension: `rho * v^2 * l / sigma`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [capillary](#capillary) for viscous effects and [bond](#bond) for gravity effects on the same surface.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The weber value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `weber_u` takes one measured number per input, in the order above; `weber_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): rho > 0; v >= 0; l > 0; sigma > 0. No formula corner and no jump: every output stays available.

### capillary

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

**More detail:** The result compares viscous stress with the surface tension scale. Multiply dynamic viscosity by speed, then divide by surface tension: `mu * v / sigma`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [weber](#weber) when inertia supplies the competing effect instead.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The capillary value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `capillary_u` takes one measured number per input, in the order above; `capillary_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): mu > 0; v >= 0; sigma > 0. No formula corner and no jump: every output stays available.

### bond

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

**More detail:** The signed result measures gravity's effect relative to surface tension. Multiply the density difference, gravity and squared length, then divide by surface tension: `drho * g * l^2 / sigma`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [weber](#weber) for motion-driven surface deformation.

**Inputs:**

- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The bond value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `bond_u` takes one measured number per input, in the order above; `bond_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): drho any sign; g > 0; l > 0; sigma > 0. No formula corner and no jump: every output stays available.

### archimedes

**In plain words:** Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.

**More detail:** The signed result compares gravity acting on a density difference with viscous resistance. Multiply density, density difference, gravity and cubed length, then divide by squared dynamic viscosity: `rho * drho * g * l^3 / mu^2`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [galilei](#galilei) when your inputs use kinematic viscosity and no density difference.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The archimedes value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `archimedes_u` takes one measured number per input, in the order above; `archimedes_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): rho > 0; drho any sign; g > 0; l > 0; mu > 0. No formula corner and no jump: every output stays available.

### galilei

**In plain words:** Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.

**More detail:** The result expresses the gravity and viscosity comparison in a squared form. Multiply gravity by cubed length, then divide by squared kinematic viscosity: `g * l^3 / nu^2`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [archimedes](#archimedes) for a definition that also includes a signed density difference.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The galilei value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `galilei_u` takes one measured number per input, in the order above; `galilei_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): g > 0; l > 0; nu > 0. No formula corner and no jump: every output stays available.

### morton

**In plain words:** Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.

**More detail:** The signed result compares material effects on a drop without requiring a drop size. Multiply gravity, the fourth power of viscosity and density difference, then divide by squared density and cubed surface tension: `g * mu^4 * drho / (rho^2 * sigma^3)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [bond](#bond) to include a chosen drop length and [weber](#weber) to include speed.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `drho` (kg/m³): signed density difference; finite, any sign.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.

**Result:** The morton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `morton_u` takes one measured number per input, in the order above; `morton_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): g > 0; mu >= 0; drho any sign; rho > 0; sigma > 0. No formula corner and no jump: every output stays available.

### ohnesorge

**In plain words:** Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.

**More detail:** The result compares viscosity with the combined inertia and surface tension scale. Divide dynamic viscosity by the square root of density times surface tension times length: `mu / sqrt(rho * sigma * l)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic), then takes a [square root](https://en.wikipedia.org/wiki/Square_root) before restoring the scale. The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [weber](#weber) and [reynolds](#reynolds) when speed is also known.

**Inputs:**

- `mu` (Pa s): dynamic viscosity; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `sigma` (N/m): surface tension; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ohnesorge value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `ohnesorge_u` takes one measured number per input, in the order above; `ohnesorge_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): mu >= 0; rho > 0; sigma > 0; l > 0. No formula corner and no jump: every output stays available.

### dean

**In plain words:** Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.

**More detail:** The result adjusts a Reynolds comparison for the curvature of a passage. Multiply the diameter-based Reynolds value by the square root of passage diameter divided by curvature diameter: `rho * v * d / mu * sqrt(d / dc)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic), then takes a [square root](https://en.wikipedia.org/wiki/Square_root) before restoring the scale. The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [reynolds](#reynolds) with length equal to passage diameter for the corresponding comparison without curvature.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `dc` (m): coil diameter; finite, greater than 0.

**Result:** The dean value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `dean_u` takes one measured number per input, in the order above; `dean_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): rho > 0; v >= 0; d > 0; mu > 0; dc > 0. No formula corner and no jump: every output stays available.

### rossby

**In plain words:** Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.

**More detail:** The result compares flow motion with the turning effect of rotation. Divide speed by the Coriolis parameter times length: `v / (f * l)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [ekman](#ekman) to compare viscosity with rotation at the same length.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The rossby value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `rossby_u` takes one measured number per input, in the order above; `rossby_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): v >= 0; f > 0; l > 0. No formula corner and no jump: every output stays available.

### ekman

**In plain words:** Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.

**More detail:** The result compares viscous spreading with rotation. Divide kinematic viscosity by the Coriolis parameter times squared length: `nu / (f * l^2)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [rossby](#rossby) alongside it when flow speed is available.

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, 0 or greater.
- `f` (rad/s): Coriolis parameter, supplied directly; finite, greater than 0.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The ekman value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `ekman_u` takes one measured number per input, in the order above; `ekman_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): nu >= 0; f > 0; l > 0. No formula corner and no jump: every output stays available.

### cauchy

**In plain words:** Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.

**More detail:** The result compares flow-driven stress with resistance to compression. Multiply density by squared speed, then divide by bulk modulus: `rho * v^2 / k_bulk`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [mach](#mach) when you know sound speed rather than bulk modulus.

**Inputs:**

- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, 0 or greater.
- `k_bulk` (Pa): bulk modulus; finite, greater than 0.

**Result:** The cauchy value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `cauchy_u` takes one measured number per input, in the order above; `cauchy_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): rho > 0; v >= 0; k_bulk > 0. No formula corner and no jump: every output stays available.

### stokes_number

**In plain words:** Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.

**More detail:** The result compares a particle's adjustment time with the time flow takes to pass a length. Multiply particle relaxation time by speed, then divide by length: `tau * v / l`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [reynolds](#reynolds) for the surrounding flow's separate viscosity comparison.

**Inputs:**

- `tau` (s): particle relaxation time; finite, 0 or greater.
- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The stokes number value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `stokes_number_u` takes one measured number per input, in the order above; `stokes_number_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): tau >= 0; v >= 0; l > 0. No formula corner and no jump: every output stays available.

### hartmann

**In plain words:** Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.

**More detail:** The result compares magnetic effects with viscous effects. Multiply magnetic flux density and length by the square root of electrical conductivity divided by dynamic viscosity: `b * l * sqrt(sigma_e / mu)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic), then takes a [square root](https://en.wikipedia.org/wiki/Square_root) before restoring the scale. The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [reynolds](#reynolds) to describe the motion and viscosity comparison in the same flow.

**Inputs:**

- `b` (T): magnetic flux density; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `sigma_e` (S/m): electrical conductivity; finite, 0 or greater.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.

**Result:** The hartmann value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `hartmann_u` takes one measured number per input, in the order above; `hartmann_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): b >= 0; l > 0; sigma_e >= 0; mu > 0. Corners and jumps: corner (vertical tangent; linear propagation fails). Where a jump leaves an output unavailable, its reason is given.

## Substance transfer and reaction

### schmidt

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

**More detail:** The result compares momentum spreading with substance spreading. Divide kinematic viscosity by substance diffusivity: `nu / d`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Combine this comparison with [reynolds_kinematic](#reynolds_kinematic) to interpret [mass_peclet](#mass_peclet).

**Inputs:**

- `nu` (m²/s): kinematic viscosity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The schmidt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `schmidt_u` takes one measured number per input, in the order above; `schmidt_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): nu > 0; d > 0. No formula corner and no jump: every output stays available.

### sherwood

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

**More detail:** The result compares transfer across a fluid boundary with substance diffusion. Multiply the transfer coefficient by length, then divide by substance diffusivity: `hm * l / d`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [mass_biot](#mass_biot) with internal material diffusivity for the corresponding internal resistance comparison.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The sherwood value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `sherwood_u` takes one measured number per input, in the order above; `sherwood_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): hm >= 0; l > 0; d > 0. No formula corner and no jump: every output stays available.

### lewis

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

**More detail:** The result compares the spreading of heat with the spreading of a substance. Divide thermal diffusivity by substance diffusivity: `alpha / d`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [prandtl](#prandtl) and [schmidt](#schmidt) to relate both spreading rates to momentum.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The lewis value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `lewis_u` takes one measured number per input, in the order above; `lewis_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): alpha > 0; d > 0. No formula corner and no jump: every output stays available.

### mass_peclet

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

**More detail:** The result compares substance carried by flow with substance spreading by diffusion. Multiply speed by length, then divide by substance diffusivity: `v * l / d`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [peclet](#peclet) for the heat-transfer version with thermal diffusivity.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): mass diffusivity; finite, greater than 0.

**Result:** The mass peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `mass_peclet_u` takes one measured number per input, in the order above; `mass_peclet_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): v >= 0; l > 0; d > 0. No formula corner and no jump: every output stays available.

### damkohler

**In plain words:** Compares the rate of a first-order reaction with transport by moving fluid. Use it to judge whether reaction or travel time has the larger effect.

**More detail:** The result compares the time for flow to pass a length with the reaction time. Multiply the first-order reaction rate constant by length, then divide by speed: `k * l / v`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [thiele_modulus](#thiele_modulus) when diffusion sets the transport time instead of flow.

**Inputs:**

- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The damkohler value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `damkohler_u` takes one measured number per input, in the order above; `damkohler_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): k >= 0; l > 0; v > 0. No formula corner and no jump: every output stays available.

### thiele_modulus

**In plain words:** Compares a first-order reaction with spreading inside a material. Use it to judge whether a substance can reach the interior before it reacts.

**More detail:** The result compares reaction with diffusion over the chosen length. Multiply length by the square root of the reaction rate constant divided by diffusivity: `l * sqrt(k / d)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic), then takes a [square root](https://en.wikipedia.org/wiki/Square_root) before restoring the scale. The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [damkohler](#damkohler) for a reaction comparison based on flow speed.

**Inputs:**

- `l` (m): characteristic length; finite, 0 or greater.
- `k` (1/s): first-order reaction rate constant; finite, 0 or greater.
- `d` (m²/s): effective diffusivity inside the material; finite, greater than 0.

**Result:** The thiele modulus value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses scaled products and a square root.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `thiele_modulus_u` takes one measured number per input, in the order above; `thiele_modulus_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): l >= 0; k >= 0; d > 0. Corners and jumps: corner (vertical tangent; linear propagation fails). Where a jump leaves an output unavailable, its reason is given.

### mass_stanton

**In plain words:** Compares substance transfer at a boundary with transport by moving fluid. Use it when you know the transfer coefficient and flow speed.

**More detail:** The result gives the substance-transfer speed as a fraction of flow speed. Divide the substance-transfer coefficient by flow speed: `hm / v`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [sherwood](#sherwood) to compare the same transfer coefficient with diffusion instead.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The mass stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `mass_stanton_u` takes one measured number per input, in the order above; `mass_stanton_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): hm >= 0; v > 0. No formula corner and no jump: every output stays available.

### mass_biot

**In plain words:** Compares substance transfer at a boundary with spreading inside a solid. Use it to compare the resistance at the surface with the resistance inside.

**More detail:** The result compares transfer at a boundary with diffusion inside a material. Multiply the boundary transfer coefficient by internal length, then divide by internal diffusivity: `hm * l / d`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [sherwood](#sherwood) when the length and diffusivity describe the fluid-side comparison instead.

**Inputs:**

- `hm` (m/s): mass transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `d` (m²/s): diffusivity inside the solid; finite, greater than 0.

**Result:** The mass biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `mass_biot_u` takes one measured number per input, in the order above; `mass_biot_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): hm >= 0; l > 0; d > 0. No formula corner and no jump: every output stays available.

## Heat transfer

### prandtl

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

**More detail:** The result compares momentum spreading with heat spreading. Multiply specific heat capacity by dynamic viscosity, then divide by thermal conductivity: `cp * mu / k`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [schmidt](#schmidt) for the analogous substance comparison and [peclet](#peclet) to include flow speed.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `mu` (Pa s): dynamic viscosity; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity; finite, greater than 0.

**Result:** The prandtl value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `prandtl_u` takes one measured number per input, in the order above; `prandtl_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): cp > 0; mu > 0; k > 0. No formula corner and no jump: every output stays available.

### nusselt

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

**More detail:** The result compares surface heat transfer with conduction through the fluid. Multiply the heat-transfer coefficient by length, then divide by fluid thermal conductivity: `h * l / k`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [biot](#biot) with solid properties for the comparison with conduction inside a body.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the fluid; finite, greater than 0.

**Result:** The nusselt value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `nusselt_u` takes one measured number per input, in the order above; `nusselt_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): h >= 0; l > 0; k > 0. No formula corner and no jump: every output stays available.

### biot

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

**More detail:** The result compares surface heat transfer with conduction inside a body. Multiply the surface coefficient by internal length, then divide by the body's thermal conductivity: `h * l / k`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [nusselt](#nusselt) when length and conductivity describe the fluid-side comparison instead.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `k` (W/(m K)): thermal conductivity of the solid; finite, greater than 0.

**Result:** The biot value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `biot_u` takes one measured number per input, in the order above; `biot_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): h >= 0; l > 0; k > 0. No formula corner and no jump: every output stays available.

### peclet

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

**More detail:** The result compares heat carried by flow with heat spreading by diffusion. Multiply speed by length, then divide by thermal diffusivity: `v * l / alpha`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [mass_peclet](#mass_peclet) for substance transport instead.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The peclet value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `peclet_u` takes one measured number per input, in the order above; `peclet_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): v >= 0; l > 0; alpha > 0. No formula corner and no jump: every output stays available.

### stanton

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

**More detail:** The result compares surface heat transfer with the flow's capacity to carry heat. Divide the heat-transfer coefficient by density, speed and specific heat capacity: `h / (rho * v * cp)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [nusselt](#nusselt) to compare the surface coefficient with conduction instead.

**Inputs:**

- `h` (W/(m² K)): heat transfer coefficient; finite, 0 or greater.
- `rho` (kg/m³): density; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.

**Result:** The stanton value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `stanton_u` takes one measured number per input, in the order above; `stanton_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): h >= 0; rho > 0; v > 0; cp > 0. No formula corner and no jump: every output stays available.

### fourier

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

**More detail:** The result measures how far heat diffusion has progressed relative to a squared length scale. Multiply thermal diffusivity by elapsed time, then divide by squared length: `alpha * t / l^2`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [biot](#biot) alongside it to describe the boundary transfer resistance in a heating problem.

**Inputs:**

- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.
- `t` (s): elapsed time; finite, 0 or greater.
- `l` (m): characteristic length; finite, greater than 0.

**Result:** The fourier value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `fourier_u` takes one measured number per input, in the order above; `fourier_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): alpha > 0; t >= 0; l > 0. No formula corner and no jump: every output stays available.

### jakob

**In plain words:** Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.

**More detail:** The signed result compares energy associated with a temperature difference with vaporization energy. Multiply specific heat capacity by temperature difference, then divide by latent heat of vaporization: `cp * dt / h_fg`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [stefan](#stefan) for the corresponding comparison with latent heat of fusion.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): wall temperature minus saturation temperature; finite, any sign.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The jakob value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `jakob_u` takes one measured number per input, in the order above; `jakob_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): cp > 0; dt any sign; h_fg > 0. No formula corner and no jump: every output stays available.

### stefan

**In plain words:** Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.

**More detail:** The signed result compares energy associated with a temperature difference with melting energy. Multiply specific heat capacity by temperature difference, then divide by latent heat of fusion: `cp * dt / l_f`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [jakob](#jakob) when the phase change is vaporization instead.

**Inputs:**

- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign.
- `l_f` (J/kg): latent heat of melting; finite, greater than 0.

**Result:** The stefan value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `stefan_u` takes one measured number per input, in the order above; `stefan_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): cp > 0; dt any sign; l_f > 0. No formula corner and no jump: every output stays available.

### graetz

**In plain words:** Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.

**More detail:** The result compares heat carried along a passage with heat diffusion across it. Multiply speed by squared diameter, then divide by axial distance and thermal diffusivity: `v * d^2 / (x * alpha)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [peclet](#peclet) with diameter as length for the comparison before including axial distance.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `d` (m): pipe diameter; finite, greater than 0.
- `x` (m): distance from the entrance; finite, greater than 0.
- `alpha` (m²/s): thermal diffusivity; finite, greater than 0.

**Result:** The graetz value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `graetz_u` takes one measured number per input, in the order above; `graetz_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): v >= 0; d > 0; x > 0; alpha > 0. No formula corner and no jump: every output stays available.

### boiling

**In plain words:** Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.

**More detail:** The result compares surface heat flux with the energy rate needed to vaporize the mass flux. Divide heat flux by mass flux and latent heat of vaporization: `q / (mass_flux * h_fg)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [jakob](#jakob) for a temperature-based comparison with vaporization energy.

**Inputs:**

- `q` (W/m²): heat flux at the surface; finite, 0 or greater.
- `mass_flux` (kg/(m² s)): mass flow per area; finite, greater than 0.
- `h_fg` (J/kg): latent heat of vaporization; finite, greater than 0.

**Result:** The boiling value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `boiling_u` takes one measured number per input, in the order above; `boiling_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): q >= 0; mass_flux > 0; h_fg > 0. No formula corner and no jump: every output stays available.

## Motion caused by heating

### grashof

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

**More detail:** The signed result compares buoyancy from heating with viscous effects. Multiply gravity, expansion coefficient, temperature difference and cubed length, then divide by squared kinematic viscosity: `g * beta * dt * l^3 / nu^2`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [rayleigh](#rayleigh) when heat spreading must also enter the comparison.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `nu` (m²/s): kinematic viscosity; finite, greater than 0.

**Result:** The grashof value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `grashof_u` takes one measured number per input, in the order above; `grashof_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): g > 0; beta any sign; dt any sign; l > 0; nu > 0. No formula corner and no jump: every output stays available.

### rayleigh

**In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

**More detail:** The signed result compares heating-driven buoyancy with both momentum and heat spreading. Multiply gravity, expansion coefficient, temperature difference and cubed length, then divide by kinematic viscosity and thermal diffusivity: `g * beta * dt * l^3 / (nu * alpha)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Compare [grashof](#grashof) and [prandtl](#prandtl), whose product gives this definition when the material inputs agree.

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

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `rayleigh_u` takes one measured number per input, in the order above; `rayleigh_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): g > 0; beta any sign; dt any sign; l > 0; nu > 0; alpha > 0. No formula corner and no jump: every output stays available.

### richardson

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

**More detail:** The signed result compares heating-driven buoyancy with imposed flow motion. Multiply gravity, expansion coefficient, temperature difference and length, then divide by squared speed: `g * beta * dt * l / v^2`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [grashof](#grashof) to compare the same buoyancy with viscosity instead.

**Inputs:**

- `g` (m/s²): acceleration due to gravity; finite, greater than 0.
- `beta` (1/K): thermal expansion coefficient; finite, any sign.
- `dt` (K): signed temperature difference; finite, any sign.
- `l` (m): characteristic length; finite, greater than 0.
- `v` (m/s): flow speed; finite, greater than 0.

**Result:** The richardson value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `richardson_u` takes one measured number per input, in the order above; `richardson_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): g > 0; beta any sign; dt any sign; l > 0; v > 0. No formula corner and no jump: every output stays available.

### eckert

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

**More detail:** The signed result compares squared speed with the heat-energy scale of a temperature difference. Divide squared speed by specific heat capacity and the nonzero temperature difference: `v^2 / (cp * dt)`. The calculation keeps a small fraction and a power of two separate using scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). The final value can still overflow or round to zero in the chosen float type.

**How it fits:** Use [prandtl](#prandtl) for a separate comparison of momentum and heat spreading.

**Inputs:**

- `v` (m/s): flow speed; finite, 0 or greater.
- `cp` (J/(kg K)): specific heat capacity; finite, greater than 0.
- `dt` (K): signed temperature difference; finite, any sign, but not 0.

**Result:** The eckert value (unit 1).

**It fails when:** An input breaks its listed rule, or the result overflows the chosen float type.

**Method:** Uses a scaled product of factors divided by a scaled product of factors.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.

**Uncertain form:** `eckert_u` takes one measured number per input, in the order above; `eckert_propagate` also takes a correlation matrix. Limits that give a near_limit warning (nominal +/- 2 standard deviations leaves the range): v >= 0; cp > 0; dt any sign; dt != 0. Corners and jumps: dt=0: excluded pole; limits -inf/+inf, slopes -inf/-inf; jump (no finite step). Where a jump leaves an output unavailable, its reason is given.

## Dimensions

### Dimension::new

**In plain words:** Records which kinds of measurement a quantity contains. Use it to describe a quantity before you combine it with others.

**More detail:** The seven stored powers describe measurement kinds rather than measured sizes. The [exponent rules](https://en.wikipedia.org/wiki/Exponentiation) use the fixed order mass, length, time, current, temperature, amount of substance and luminous intensity. Construction stores every supplied `i32` value exactly.

**How it fits:** Pass the result to [Dimension::product](#dimensionproduct) to combine kinds or [format_dimension](#format_dimension) to display them.

**Inputs:**

- `m`, `l`, `t`, `i`, `theta`, `n`, `j` (unit 1): powers of mass, length, time, current, temperature, amount of substance and luminous intensity; each accepts every `i32` value.

**Result:** A dimension with these seven powers.

**It fails when:** Never.

**Method:** Stores the seven integer exponents in order.

### Dimension::is_dimensionless

**In plain words:** Checks whether all measurement kinds cancel. Use it to check the dimension of a ratio or product.

**More detail:** A true result means no base measurement kind remains. The test checks all seven [exponents](https://en.wikipedia.org/wiki/Exponentiation) for zero without changing the dimension.

**How it fits:** Use it on the output of [product_dimension](#product_dimension) to check whole-number group powers.

**Inputs:**

- `self` (unit 1): any dimension, with every `i32` exponent allowed.

**Result:** True if every exponent is zero; false otherwise.

**It fails when:** Never.

**Method:** Tests each exponent for zero.

### Dimension::product

**In plain words:** Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.

**More detail:** The result describes a product without multiplying any measured values. The [product rule for powers](https://en.wikipedia.org/wiki/Exponentiation) adds corresponding base exponents. Each addition must fit in `i32`.

**How it fits:** Use [Dimension::quotient](#dimensionquotient) for division or [product_dimension](#product_dimension) for a list of powered quantities.

**Inputs:**

- `self`, `other` (unit 1): dimensions; each exponent accepts every `i32` value.

**Result:** The resulting dimension.

**It fails when:** An output exponent is outside the `i32` range.

**Method:** It adds corresponding exponents with checked integer arithmetic.

### Dimension::quotient

**In plain words:** Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.

**More detail:** The result describes the units left after division. The [quotient rule for powers](https://en.wikipedia.org/wiki/Exponentiation) subtracts the divisor dimension from the numerator dimension one base exponent at a time. Each subtraction must fit in `i32`.

**How it fits:** Use [Dimension::product](#dimensionproduct) for multiplication and [Dimension::is_dimensionless](#dimensionis_dimensionless) to test cancellation.

**Inputs:**

- `self`, `other` (unit 1): dimensions; each exponent accepts every `i32` value.

**Result:** The resulting dimension.

**It fails when:** An output exponent is outside the `i32` range.

**Method:** It subtracts corresponding exponents with checked integer arithmetic.

### Dimension::power

**In plain words:** Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.

**More detail:** The result describes a quantity raised to the supplied whole-number power. The [power rule](https://en.wikipedia.org/wiki/Exponentiation) multiplies every base exponent by that power. Each product must fit in `i32`.

**How it fits:** Use [product_dimension](#product_dimension) when several dimensions each need a different power.

**Inputs:**

- `self` (unit 1): any dimension.
- `k` (unit 1): the power; every `i32` value is allowed.

**Result:** The resulting dimension.

**It fails when:** An output exponent is outside the `i32` range.

**Method:** Multiplies each exponent by the given integer with checked arithmetic.

## Exact fractions

The rows below describe the shared exact fraction type `ricemath_core::Fraction` (crate alias `num_core`), the same type as in the other exact libraries. In Rust the old name `Rational` is a deprecated alias of `Fraction`, and `new` and the checked methods give `Option` in place of `Result` (Rust API change for release 0.2.0). Exponents of this library still must fit `i64`: a result that does not fit is `Error::NoValue`.

### Rational::from_int

**In plain words:** Stores a whole number as an exact fraction. Use it when a later calculation needs fractions.

**More detail:** The result is the supplied whole number over one. This [rational number](https://en.wikipedia.org/wiki/Rational_number) representation preserves every `i64` input exactly.

**How it fits:** Use [Rational::new](#rationalnew) when the denominator differs from one.

**Inputs:**

- `n` (unit 1): every `i64` value.

**Result:** The fraction with numerator `n` and denominator 1.

**It fails when:** Never.

**Method:** Stores the integer over one.

### Rational::new

**In plain words:** Makes an exact fraction from two whole numbers. Use it when rounding would lose information.

**More detail:** The result stores the same fraction with common factors removed and a positive denominator. Reduction divides both parts by their [greatest common divisor](https://en.wikipedia.org/wiki/Greatest_common_divisor). The code reduces in `i128` before checking that both stored parts fit in `i64`.

**How it fits:** Read its parts with [Rational::numer](#rationalnumer) and [Rational::denom](#rationaldenom).

**Inputs:**

- `num` (unit 1): numerator; every `i64` value.
- `den` (unit 1): denominator; every nonzero `i64` value.

**Result:** A reduced fraction with a positive denominator.

**It fails when:** The denominator is zero, or a reduced numerator or positive denominator does not fit in `i64`.

**Method:** Divides by the greatest common divisor and makes the denominator positive.

### Rational::numer

**In plain words:** Reads the top number of an exact fraction. Use it to inspect or print the fraction.

**More detail:** The returned whole number carries the sign of the fraction. It reads the stored numerator of the reduced [rational number](https://en.wikipedia.org/wiki/Rational_number) exactly without recalculation.

**How it fits:** Read [Rational::denom](#rationaldenom) too when displaying the fraction.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** The signed numerator (`i64`, unit 1).

**It fails when:** Never.

**Method:** Reads or tests the stored reduced numerator or denominator.

### Rational::denom

**In plain words:** Reads the bottom number of an exact fraction. Use it to inspect or print the fraction.

**More detail:** The returned whole number is always positive. It reads the stored denominator of the reduced [rational number](https://en.wikipedia.org/wiki/Rational_number) exactly without recalculation.

**How it fits:** Pair it with [Rational::numer](#rationalnumer) to reconstruct the fraction.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** The positive denominator (`i64`, unit 1).

**It fails when:** Never.

**Method:** Reads or tests the stored reduced numerator or denominator.

### Rational::is_zero

**In plain words:** Checks whether an exact fraction is zero. Use it before division or when testing a result.

**More detail:** A true result means the fraction has value zero. Since a [rational number](https://en.wikipedia.org/wiki/Rational_number) has a nonzero denominator here, the test only needs to compare its numerator with zero.

**How it fits:** Use [Rational::is_integer](#rationalis_integer) to test a different property of the stored fraction.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** True if the numerator is zero; false otherwise.

**It fails when:** Never.

**Method:** Reads or tests the stored reduced numerator or denominator.

### Rational::is_integer

**In plain words:** Checks whether an exact fraction is a whole number. Use it before treating a fraction as an integer.

**More detail:** A true result means the fraction needs no fractional part. Since the [rational number](https://en.wikipedia.org/wiki/Rational_number) is already reduced, the test only checks whether its denominator equals one.

**How it fits:** Use [Rational::numer](#rationalnumer) to read that whole number after this test succeeds.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** True if the denominator is one; false otherwise.

**It fails when:** Never.

**Method:** Reads or tests the stored reduced numerator or denominator.

### Rational::checked_add

**In plain words:** Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.

**More detail:** The result is the exact sum of the fractions `a/b` and `c/d`. [Fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) forms `(a * d + c * b) / (b * d)` in `i128`, then reduces by the greatest common divisor. The reduced numerator and positive denominator must fit in `i64`.

**How it fits:** Use [Rational::new](#rationalnew) to construct the operands and [Rational::numer](#rationalnumer) to inspect the result.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.
- `other` (unit 1): any `Rational` value.

**Result:** The exact sum of `self` and `other` (unit 1).

**It fails when:** the reduced result does not fit in `i64`.

**Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### Rational::checked_sub

**In plain words:** Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.

**More detail:** The result is the exact difference of the fractions `a/b` and `c/d`. [Fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) forms `(a * d - c * b) / (b * d)` in `i128`, then reduces by the greatest common divisor. The reduced numerator and positive denominator must fit in `i64`.

**How it fits:** Use [Rational::new](#rationalnew) to construct the operands and [Rational::numer](#rationalnumer) to inspect the result.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.
- `other` (unit 1): any `Rational` value.

**Result:** The exact difference, `self` minus `other` (unit 1).

**It fails when:** the reduced result does not fit in `i64`.

**Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### Rational::checked_mul

**In plain words:** Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.

**More detail:** The result is the exact product of the fractions `a/b` and `c/d`. [Fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) forms `(a * c) / (b * d)` in `i128`, then reduces by the greatest common divisor. The reduced numerator and positive denominator must fit in `i64`.

**How it fits:** Use [Rational::new](#rationalnew) to construct the operands and [Rational::numer](#rationalnumer) to inspect the result.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.
- `other` (unit 1): any `Rational` value.

**Result:** The exact product of `self` and `other` (unit 1).

**It fails when:** the reduced result does not fit in `i64`.

**Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### Rational::checked_div

**In plain words:** Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.

**More detail:** The result is the exact quotient of the fractions `a/b` and `c/d`. [Fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) forms `(a * d) / (b * c)` in `i128`, then reduces by the greatest common divisor. The reduced numerator and positive denominator must fit in `i64`. A zero divisor is rejected.

**How it fits:** Use [Rational::new](#rationalnew) to construct the operands and [Rational::numer](#rationalnumer) to inspect the result.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.
- `other` (unit 1): any `Rational` value; must be nonzero.

**Result:** The exact quotient, `self` divided by `other` (unit 1).

**It fails when:** The divisor is zero, or the reduced result does not fit in `i64`.

**Method:** Computes in wider integers, reduces the fraction and checks its stored range.

### Rational::checked_neg

**In plain words:** Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.

**More detail:** The result has the opposite sign with the same size. Exact [fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) negates the numerator in `i128` and reduces the result. Negating the smallest `i64` numerator fails when its positive counterpart cannot fit in `i64`.

**How it fits:** Use [Rational::checked_sub](#rationalchecked_sub) to subtract a fraction from another directly.

**Inputs:**

- `self` (unit 1): any `Rational` value; its numerator is `i64` and its positive denominator is `i64`.

**Result:** The fraction with the opposite sign (unit 1).

**It fails when:** The numerator is `i64::MIN`.

**Method:** Negates the numerator in wider integer arithmetic and reduces the result.

## Matrices and groups

### Echelon::new

**In plain words:** Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.

**More detail:** The result records exactly which dimension columns are independent. [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) makes each pivot one and removes the other entries in its column using exact fractions. Inputs are limited to 1 to 16 variables with base exponents from -16 to 16.

**How it fits:** Read the result with [Echelon::rank](#echelonrank), [Echelon::pivots](#echelonpivots) and [Echelon::entry](#echelonentry).

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.

**Result:** An exact reduced matrix with seven rows. 

**It fails when:** The variable list breaks its listed limits.

**Method:** Uses exact rational row reduction.

### rank

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

**More detail:** The count tells how many independent dimension columns the inputs contain. It builds the exact [Gauss–Jordan reduction](https://en.wikipedia.org/wiki/Gaussian_elimination) and returns its pivot count. Seven base dimensions limit the count to seven.

**How it fits:** Use [Echelon::new](#echelonnew) instead when you also need to inspect the reduced entries.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.

**Result:** The rank (unit 1), from 0 to 7; the group count is the variable count minus rank.

**It fails when:** The variable list breaks its listed limits.

**Method:** Uses exact rational row reduction.

**Sources:** `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.

**Uncertain form:** none. `rank` takes plain numbers only.

### Echelon::rank

**In plain words:** Counts the independent columns in a reduced table. Use it after you have built the table.

**More detail:** The result is the number of pivot columns already found during construction. Reading this stored [matrix rank](https://en.wikipedia.org/wiki/Rank_(linear_algebra)) repeats no elimination and introduces no rounding.

**How it fits:** Subtract it from [Echelon::variables](#echelonvariables) to find the number of independent groups.

**Inputs:**

- `self` (unit 1): any matrix made by `Echelon::new`.

**Result:** The rank (unit 1), from 0 to 7.

**It fails when:** Never.

**Method:** Reads the stored matrix metadata.

### Echelon::variables

**In plain words:** Counts all input measurements in a reduced table. Use it to know how many columns you can read.

**More detail:** The result counts the original measurement columns, including dependent ones. It reads the stored width of the [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)) and does not reduce it again.

**How it fits:** Use this count to bound column positions passed to [Echelon::entry](#echelonentry).

**Inputs:**

- `self` (unit 1): any matrix made by `Echelon::new`.

**Result:** The column count (unit 1), from 1 to 16.

**It fails when:** Never.

**Method:** Reads the stored matrix metadata.

### Echelon::pivots

**In plain words:** Shows which input measurements supply independent information. Use their positions to choose repeating variables.

**More detail:** The returned positions identify the columns used as leading columns during reduction. It borrows the stored [pivot](https://en.wikipedia.org/wiki/Pivot_element) list in input order without recalculation.

**How it fits:** Use [default_repeating](#default_repeating) to copy these positions into a caller-supplied output list.

**Inputs:**

- `self` (unit 1): any matrix made by `Echelon::new`.

**Result:** A borrowed list of rank column indices (unit 1), in increasing order.

**It fails when:** Never.

**Method:** Reads the stored matrix metadata.

### Echelon::entry

**In plain words:** Reads one exact value from a reduced table. Use it to inspect a relationship between measurements.

**More detail:** The result is a stored exact fraction rather than a rounded estimate. A bounds check selects an entry of the reduced [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)), or returns zero outside its fixed seven-by-sixteen storage. Columns beyond the active variable count are stored as zero.

**How it fits:** Use [Echelon::variables](#echelonvariables) for the active width and [Rational::numer](#rationalnumer) to inspect the result.

**Inputs:**

- `self` (unit 1): any reduced matrix.
- `row`, `column` (unit 1): any `usize` indices; active rows are 0 to 6 and active columns are 0 to the variable count minus 1.

**Result:** The exact fraction at that position (unit 1); zero outside the stored table of 7 rows and 16 columns.

**It fails when:** Never.

**Method:** Reads the stored entry with bounds checks.

### product_dimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

**More detail:** The result states which measurement kinds remain after all powered factors are multiplied. The [exponent rules](https://en.wikipedia.org/wiki/Exponentiation) give a sum of input exponents weighted by the supplied powers for each base dimension. Accumulation uses `i128`, then each resulting exponent must fit in `i32`.

**How it fits:** Apply [Dimension::is_dimensionless](#dimensionis_dimensionless) to test whether the resulting units cancel.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `exponents` (unit 1): one `i64` power for each variable; every `i64` value is allowed.

**Result:** The dimension of the product.

**It fails when:** The variables are invalid, the list lengths differ, or a resulting exponent is outside `i32`.

**Method:** Sums the weighted dimension exponents in wider integer arithmetic.

**Sources:** `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.

**Uncertain form:** none. `product_dimension` takes plain numbers only.

### nullspace_basis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

**More detail:** Each returned row gives one independent whole-number way to cancel all dimensions. Exact [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) sets one free column at a time, then solves its pivot entries. A [least common multiple](https://en.wikipedia.org/wiki/Least_common_multiple) clears denominators and a greatest common divisor removes common factors. The chosen free entry is positive, and checked integer operations reject a result outside their range.

**How it fits:** Use [product_dimension](#product_dimension) to check a row, or [pi_groups](#pi_groups) for rational powers tied to chosen repeating variables.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): output rows of 16 `i64` entries; at least variable count minus rank rows.

**Result:** The number of rows written; each row holds integer powers, with unused entries zero and later rows unchanged.

**It fails when:** The variables are invalid, output space is short, or an exact result exceeds its integer range.

**Method:** Reduces the matrix and makes each free-column vector a primitive integer vector.

**Sources:** no outside source (a definition of this library). Status: complete.

**Uncertain form:** none. `nullspace_basis` takes plain numbers only.

### default_repeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

**More detail:** The returned positions select the first columns that add independent dimension information. Exact [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) finds the pivots in input order and copies their positions. The required output count equals the rank.

**How it fits:** Pass the written positions to [pi_groups](#pi_groups), or use [repeating_by_preference](#repeating_by_preference) to control selection order.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; the first independent variable indices, in input order; later entries are unchanged.

**It fails when:** The variables are invalid or output space is short.

**Method:** Uses exact rational row reduction.

**Sources:** no outside source (a definition of this library). Status: complete.

**Uncertain form:** none. `default_repeating` takes plain numbers only.

### repeating_by_preference

**In plain words:** Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.

**More detail:** The returned positions refer to the original input list in your preference order. The function rearranges columns by that order, applies exact [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination), then maps pivot positions back. The order must include every input position exactly once.

**How it fits:** Pass its selected positions to [pi_groups](#pi_groups), or use [default_repeating](#default_repeating) for input order.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `order` (unit 1): every variable index exactly once, in preference order.
- `out` (unit 1): an index buffer with at least rank entries.

**Result:** The count written; independent variable indices in preference order, with later entries unchanged.

**It fails when:** The variables are invalid, order is not a permutation, or output space is short.

**Method:** Uses exact rational row reduction.

**Sources:** no outside source (a definition of this library). Status: complete.

**Uncertain form:** none. `repeating_by_preference` takes plain numbers only.

### is_repeating_set

**In plain words:** Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.

**More detail:** A true result means the chosen variables are enough to cancel every input dimension and are independent of one another. Exact [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) compares their rank and count with the full input rank. A valid but dependent or wrong-sized selection gives false, while duplicate or out-of-range positions give an error.

**How it fits:** Call it before [pi_groups](#pi_groups) when checking a user-selected set, or let [default_repeating](#default_repeating) choose one.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): distinct indices, each less than the variable count.

**Result:** True for an independent set of rank variables; false for dependent sets or a wrong count.

**It fails when:** The variables are invalid or an index is repeated or outside the variable list.

**Method:** Uses exact rational row reduction.

**Sources:** no outside source (a definition of this library). Status: complete.

**Uncertain form:** none. `is_repeating_set` takes plain numbers only.

### pi_groups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

**More detail:** Each output row assigns power one to a different nonrepeating variable and solves the repeating powers needed to cancel its dimensions. The method puts repeating columns first and uses exact [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) to solve those powers. It preserves original variable positions in every row and supports 1 to 16 variables with base exponents from -16 to 16.

**How it fits:** Choose positions with [default_repeating](#default_repeating), then pass a written row to [pi_value](#pi_value) if its powers meet that function's limits.

**Inputs:**

- `vars` (unit 1): 1 to 16 dimensions; each base exponent is from -16 to 16.
- `repeating` (unit 1): rank distinct valid variable indices; their dimensions must be independent.
- `out` (unit 1): rows of 16 rational powers; at least variable count minus rank rows.

**Result:** The number of groups written; one row per nonrepeating variable in input order, with its power 1; unused entries are zero and later rows unchanged.

**It fails when:** The variables or repeating set are invalid, output space is short, or exact arithmetic exceeds its range.

**Method:** Uses exact rational row reduction.

**Sources:** `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.

**Uncertain form:** none. `pi_groups` takes plain numbers only.

### pi_value

**In plain words:** Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.

**More detail:** The result is the product of each measured value raised to its supplied power. Scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) doubles the powers to make whole-number factor counts, then takes a square root. Powers must be whole or half-integers from -16 to 16, and all values must be positive and finite. The function does not check whether the supplied powers cancel dimensions, and a tiny result can round to zero.

**How it fits:** Use [pi_groups](#pi_groups) to derive dimension-canceling powers, or [prototype_value](#prototype_value) to match a group between two systems.

**Inputs:**

- `group` (unit 1): 1 to 16 rational powers; reduced denominators 1 or 2, with powers from -16 to 16.
- `values` (coherent units matching the group): one finite, positive value for each power.

**Result:** The group value (unit 1 for powers that cancel the input dimensions).

**It fails when:** The powers break their rules, values have the wrong count or are not finite and positive, or the result overflows.

**Method:** Uses scaled products and a square root for half-integer powers.

**Sources:** `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.

**Uncertain form:** none. `pi_value` takes plain numbers only.

### prototype_value

**In plain words:** Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.

**More detail:** The result is the missing full-size measurement that makes one group equal to the model group. Scaled [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) forms products of model values and known full-size ratios, then takes a square root. The unknown power must be one or negative one, and even its unused placeholder must be positive and finite. Matching one group does not establish agreement of every other group, and a tiny result can round to zero.

**How it fits:** Use [pi_value](#pi_value) to compare group values and [pi_groups](#pi_groups) to derive the group powers.

**Inputs:**

- `group` (unit 1): 1 to 16 rational powers; reduced denominators 1 or 2, with powers from -16 to 16.
- `model` (coherent units): one finite, positive measurement per power.
- `prototype` (same coherent units): one finite, positive measurement per power, including a positive placeholder at the unknown position.
- `unknown` (unit 1): a valid group index whose power is 1 or -1.

**Result:** The unknown prototype measurement, in the same unit as that model entry.

**It fails when:** The group, model, prototype or unknown breaks its listed rules, or the result overflows.

**Method:** Solves the equal group values with scaled products and a square root.

**Sources:** `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.

**Uncertain form:** none. `prototype_value` takes plain numbers only.

## Dimension text and definitions

### format_dimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

**More detail:** The result is a compact description of the seven base powers, with zero powers omitted. Formatting writes symbols and decimal exponents in the fixed base order using [UTF-8](https://en.wikipedia.org/wiki/UTF-8) text. A dimension with no nonzero powers becomes `1`, and the complete output must fit in the caller's buffer.

**How it fits:** Use [parse_dimension](#parse_dimension) to read this text back into a dimension.

**Inputs:**

- `d` (unit 1): any dimension with `i32` exponents.
- `buf` (bytes): a writable buffer large enough for the complete UTF-8 text.

**Result:** Text borrowed from the buffer, such as `M L^-1 T^-2`; `1` means no units.

**It fails when:** The buffer is too short.

**Method:** Writes nonzero powers in base-quantity order.

**Sources:** `SI Brochure (the seven base quantity symbols) (BIPM, unknown)`: not read by the authors. Status: complete.

**Uncertain form:** none. `format_dimension` takes plain numbers only.

### parse_dimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

**More detail:** The result stores the total power of each base symbol in the input. The parser reads one text piece, or [token](https://en.wikipedia.org/wiki/Lexical_analysis), at a time and adds repeated powers with checked integer arithmetic. Individual powers must fit in `i32`, and a running sum outside `i32` is rejected.

**How it fits:** Use [format_dimension](#format_dimension) to write a consistent spelling of the result, then [rank](#rank) to compare it with other dimensions.

**Inputs:**

- `text` (no physical units): `1` alone, or symbols `M L T I Θ N J` with optional signed decimal `i32` powers after `^`; `Theta` also means `Θ`; separators are spaces, `*` or `·`.

**Result:** The parsed dimension; repeated symbols have their powers added.

**It fails when:** The text breaks the grammar, an individual power does not fit in `i32`, or a sum of powers overflows `i32`.

**Method:** Splits symbols and powers, then adds matching exponents with checked arithmetic.

**Sources:** `SI Brochure (the seven base quantity symbols) (BIPM, unknown)`: not read by the authors. Status: complete.

**Uncertain form:** none. `parse_dimension` takes plain numbers only.

### catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

**More detail:** The result describes definitions rather than calculating measured values. Reading the fixed table of [dimensionless quantities](https://en.wikipedia.org/wiki/Dimensionless_quantity) returns shared data without copying or allocating it. The table contains 23 definitions and does not list every named-number function on this page.

**How it fits:** Use [find](#find) to look up one symbol or [reynolds](#reynolds) to calculate a named value.

**Inputs:**

- None.

**Result:** A borrowed list of 23 named definitions, including factor dimensions and powers; Reynolds has two calculation forms.

**It fails when:** Never.

**Method:** Returns a fixed table of definitions.

**Sources:** `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors. Status: open gap: table typed from the stub doc; no source was read.

**Uncertain form:** none. `catalog` takes plain numbers only.

### find

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

**More detail:** The result is the stored definition whose symbol exactly matches the input. A [linear search](https://en.wikipedia.org/wiki/Linear_search) checks each catalog entry in turn. It performs no case folding or space removal.

**How it fits:** Use [catalog](#catalog) to list the symbols accepted by this lookup.

**Inputs:**

- `symbol` (text, no physical units): an exact catalog symbol such as `Re`; case and spaces matter.

**Result:** A borrowed definition with its name, calculation function and factors.

**It fails when:** The symbol is not in the catalog.

**Method:** Searches the fixed table for an exact symbol match.

**Sources:** no outside source (a definition of this library). Status: complete.

**Uncertain form:** none. `find` takes plain numbers only.

## Float operations

These methods belong to `Float`, the shared interface for `f32` and `f64`.
They return values directly, including infinity or NaN where stated.
They do not return `Error`.

### Float::from_f64

**In plain words:** Changes a number to the float type you chose. Use it in code that supports both float types.

**More detail:** The result uses the selected float type to represent the input. Native [floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) leaves `f64` unchanged or rounds to `f32`, choosing the even last bit for an exact tie. Narrowing can produce infinity or zero when the input exceeds the smaller type's range.

**How it fits:** Use [Float::is_finite](#floatis_finite) to check the converted value and [Float::to_f64](#floatto_f64) to widen it again.

**Inputs:**

- `v` (same units as output): any `f64` value, including infinity and NaN.

**Result:** The nearest representable value; narrowing can round, overflow to infinity or underflow to zero.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Uses the native conversion with round-to-nearest, ties-to-even.

### Float::to_f64

**In plain words:** Reads a float as a wider number. Use it when you need an exact conversion to `f64`.

**More detail:** The result preserves every finite supported input exactly in `f64`. [Floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) widens `f32` or returns an existing `f64` unchanged. Widening cannot recover information lost during an earlier narrowing.

**How it fits:** Use [Float::from_f64](#floatfrom_f64) for conversion in the other direction.

**Inputs:**

- `self` (same units as output): any supported float.

**Result:** The value as `f64`; finite values convert exactly.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Converts to the wider type or returns the original `f64`.

### Float::abs

**In plain words:** Removes the sign from a number. Use it when only the size matters.

**More detail:** The result keeps the input size while removing its negative sign. Clearing the [sign bit](https://en.wikipedia.org/wiki/Sign_bit) changes negative zero to positive zero and preserves NaN as NaN.

**How it fits:** Use [Float::is_finite](#floatis_finite) if the result must exclude infinity and NaN.

**Inputs:**

- `self` (same units as output): any supported float.

**Result:** The absolute value; negative zero becomes positive zero and NaN remains NaN.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Clears the sign bit.

### Float::sqrt

**In plain words:** Finds a number whose square matches the input. Use it when a calculation needs a square root.

**More detail:** The result squared matches a nonnegative input up to float rounding. The [square-root method](https://en.wikipedia.org/wiki/Square_root) calls `libm` for the selected float type. Negative finite values other than negative zero produce NaN.

**How it fits:** Use [Float::is_finite](#floatis_finite) to reject NaN or infinity after the call.

**Inputs:**

- `self` (squared output units): any supported float; negative finite inputs give NaN.

**Result:** The square root, including NaN for negative inputs other than negative zero.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Calls the square-root function in `libm`.

### Float::frexp

**In plain words:** Separates a number into a small fraction and a power of two. Use it to calculate with very large or small numbers.

**More detail:** The returned pair represents the original value as a fraction times an integer power of two. The [binary split](https://en.wikipedia.org/wiki/Frexp) is exact for finite values, with a nonzero fraction between one-half inclusive and one exclusive in absolute value. Keeping this fraction, or mantissa, separate from the scale helps avoid intermediate overflow.

**How it fits:** Use [Float::ldexp](#floatldexp) to restore the value from the returned fraction and exponent.

**Inputs:**

- `self` (same units as the fraction): any supported float.

**Result:** A fraction and integer exponent with value = fraction × 2^exponent; finite nonzero fractions have absolute value from 0.5 inclusive to 1 exclusive; zero gives (0, 0).

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Calls the exact binary split in `libm`.

### Float::ldexp

**In plain words:** Changes the size of a number by a power of two. Use it to restore a value after a scaled calculation.

**More detail:** The result rescales the input by an integer power of two. [Binary scaling](https://en.wikipedia.org/wiki/C_mathematical_functions) calls `libm` without constructing that power as a separate float. The final result can still overflow to infinity or lose precision at the smallest magnitudes.

**How it fits:** Use [Float::frexp](#floatfrexp) to split a value and [Float::is_finite](#floatis_finite) to check the restored result.

**Inputs:**

- `self` (same units as output): any supported float.
- `e` (unit 1): every `i32` exponent.

**Result:** The value multiplied by 2^e; overflow can give infinity and tiny results can round.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Calls binary scaling in `libm`.

### Float::is_finite

**In plain words:** Checks whether a float is an ordinary bounded number. Use it before a calculation that cannot accept infinity or an undefined value.

**More detail:** A true result includes ordinary values, very small finite values and both signed zeros. [Floating-point classification](https://en.wikipedia.org/wiki/Floating-point_arithmetic) rejects infinity and NaN without changing the input.

**How it fits:** Use it after [Float::from_f64](#floatfrom_f64) or [Float::ldexp](#floatldexp) when a later calculation requires finite values.

**Inputs:**

- `self` (any units): any supported float.

**Result:** False for infinity or NaN; true otherwise.

**It fails when:** It never returns an error; the result follows float arithmetic.

**Method:** Tests the float classification.

## Uncertainty

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/guide/numbers-with-an-uncertainty.md) has one worked example, warnings, unavailable outputs and correlated inputs.

Plain calls above remain the first choice when inputs are exact. Add `_u` and wrap
each input in `Measured` to carry a standard deviation in the same unit.
The `Measured` type (with `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field`) is the shared type of `ricemath_core::measured`, so a measured value goes between the ricemath libraries with no conversion.

```rust
use ricemath_dimensional::{mach, mach_u, uncertain::Measured};
let plain = mach(2.0_f64, 4.0)?;
let measured = mach_u(Measured::new(2.0_f64, 0.1)?, Measured::exact(4.0))?;
```

The result value has the plain result’s bits. Standard deviations use analytic
first-order propagation. Large uncertainties or nonlinear formulas can require
a fuller distribution model. The optional correlation matrix belongs to the
`_propagate` call; its gradient includes exact inputs. Invalid nominal inputs
keep their plain errors. All-exact `_u` inputs give zero standard deviation.

### reynolds_u

**In plain words:** Calculates the reynolds number with input standard deviations.

**Inputs:** Measured inputs rho, v, l, mu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### reynolds_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### reynolds_kinematic_u

**In plain words:** Calculates the reynolds kinematic number with input standard deviations.

**Inputs:** Measured inputs v, l, nu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### reynolds_kinematic_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds kinematic number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### mach_u

**In plain words:** Calculates the mach number with input standard deviations.

**Inputs:** Measured inputs v, c in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, c. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### mach_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mach number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, c. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### froude_u

**In plain words:** Calculates the froude number with input standard deviations.

**Inputs:** Measured inputs v, g, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, g, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### froude_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the froude number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, g, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### euler_u

**In plain words:** Calculates the euler number with input standard deviations.

**Inputs:** Measured inputs dp, rho, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### euler_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the euler number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### strouhal_u

**In plain words:** Calculates the strouhal number with input standard deviations.

**Inputs:** Measured inputs f, l, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: f, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### strouhal_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the strouhal number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: f, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### knudsen_u

**In plain words:** Calculates the knudsen number with input standard deviations.

**Inputs:** Measured inputs lambda, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: lambda, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### knudsen_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the knudsen number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: lambda, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### weber_u

**In plain words:** Calculates the weber number with input standard deviations.

**Inputs:** Measured inputs rho, v, l, sigma in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### weber_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the weber number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### capillary_u

**In plain words:** Calculates the capillary number with input standard deviations.

**Inputs:** Measured inputs mu, v, sigma in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, v, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### capillary_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the capillary number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, v, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### bond_u

**In plain words:** Calculates the bond number with input standard deviations.

**Inputs:** Measured inputs drho, g, l, sigma in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### bond_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the bond number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### grashof_u

**In plain words:** Calculates the grashof number with input standard deviations.

**Inputs:** Measured inputs g, beta, dt, l, nu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### grashof_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the grashof number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### rayleigh_u

**In plain words:** Calculates the rayleigh number with input standard deviations.

**Inputs:** Measured inputs g, beta, dt, l, nu, alpha in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### rayleigh_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rayleigh number.

**Inputs:** Arrays of 6 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### richardson_u

**In plain words:** Calculates the richardson number with input standard deviations.

**Inputs:** Measured inputs g, beta, dt, l, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### richardson_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the richardson number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, v. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### eckert_u

**In plain words:** Calculates the eckert number with input standard deviations.

**Inputs:** Measured inputs v, cp, dt in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, cp. Smooth zero crossings of signed inputs need no warning. Eckert is unavailable when the two-sigma interval for dt reaches zero.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### eckert_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the eckert number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, cp. Smooth zero crossings of signed inputs need no warning. Eckert is unavailable when the two-sigma interval for dt reaches zero.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### archimedes_u

**In plain words:** Calculates the archimedes number with input standard deviations.

**Inputs:** Measured inputs rho, drho, g, l, mu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, g, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### archimedes_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the archimedes number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, g, l, mu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### galilei_u

**In plain words:** Calculates the galilei number with input standard deviations.

**Inputs:** Measured inputs g, l, nu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### galilei_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the galilei number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, l, nu. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### morton_u

**In plain words:** Calculates the morton number with input standard deviations.

**Inputs:** Measured inputs g, mu, drho, rho, sigma in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, mu, rho, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### morton_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the morton number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: g, mu, rho, sigma. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### ohnesorge_u

**In plain words:** Calculates the ohnesorge number with input standard deviations.

**Inputs:** Measured inputs mu, rho, sigma, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, rho, sigma, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### ohnesorge_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ohnesorge number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: mu, rho, sigma, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### dean_u

**In plain words:** Calculates the dean number with input standard deviations.

**Inputs:** Measured inputs rho, v, d, mu, dc in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, d, mu, dc. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### dean_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the dean number.

**Inputs:** Arrays of 5 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, d, mu, dc. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### rossby_u

**In plain words:** Calculates the rossby number with input standard deviations.

**Inputs:** Measured inputs v, f, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### rossby_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rossby number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### ekman_u

**In plain words:** Calculates the ekman number with input standard deviations.

**Inputs:** Measured inputs nu, f, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### ekman_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ekman number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, f, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### cauchy_u

**In plain words:** Calculates the cauchy number with input standard deviations.

**Inputs:** Measured inputs rho, v, k_bulk in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, k_bulk. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### cauchy_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the cauchy number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: rho, v, k_bulk. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### stokes_number_u

**In plain words:** Calculates the stokes number number with input standard deviations.

**Inputs:** Measured inputs tau, v, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: tau, v, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### stokes_number_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stokes number number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: tau, v, l. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### hartmann_u

**In plain words:** Calculates the hartmann number with input standard deviations.

**Inputs:** Measured inputs b, l, sigma_e, mu in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: b, l, sigma_e, mu. Smooth zero crossings of signed inputs need no warning. It is unavailable when sigma_e is 0 and has a deviation: the slope is vertical there. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### hartmann_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the hartmann number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: b, l, sigma_e, mu. Smooth zero crossings of signed inputs need no warning. It is unavailable when sigma_e is 0 and has a deviation: the slope is vertical there. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### prandtl_u

**In plain words:** Calculates the prandtl number with input standard deviations.

**Inputs:** Measured inputs cp, mu, k in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, mu, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### prandtl_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the prandtl number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, mu, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### nusselt_u

**In plain words:** Calculates the nusselt number with input standard deviations.

**Inputs:** Measured inputs h, l, k in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### nusselt_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the nusselt number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### biot_u

**In plain words:** Calculates the biot number with input standard deviations.

**Inputs:** Measured inputs h, l, k in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### biot_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the biot number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, l, k. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### peclet_u

**In plain words:** Calculates the peclet number with input standard deviations.

**Inputs:** Measured inputs v, l, alpha in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### peclet_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the peclet number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, alpha. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### stanton_u

**In plain words:** Calculates the stanton number with input standard deviations.

**Inputs:** Measured inputs h, rho, v, cp in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, rho, v, cp. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### stanton_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stanton number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: h, rho, v, cp. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### fourier_u

**In plain words:** Calculates the fourier number with input standard deviations.

**Inputs:** Measured inputs alpha, t, l in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, t, l. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### fourier_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the fourier number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, t, l. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### jakob_u

**In plain words:** Calculates the jakob number with input standard deviations.

**Inputs:** Measured inputs cp, dt, h_fg in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, h_fg. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### jakob_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the jakob number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, h_fg. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### stefan_u

**In plain words:** Calculates the stefan number with input standard deviations.

**Inputs:** Measured inputs cp, dt, l_f in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, l_f. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### stefan_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stefan number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: cp, l_f. Smooth zero crossings of signed inputs need no warning. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### graetz_u

**In plain words:** Calculates the graetz number with input standard deviations.

**Inputs:** Measured inputs v, d, x, alpha in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, d, x, alpha. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### graetz_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the graetz number.

**Inputs:** Arrays of 4 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, d, x, alpha. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### boiling_u

**In plain words:** Calculates the boiling number with input standard deviations.

**Inputs:** Measured inputs q, mass_flux, h_fg in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: q, mass_flux, h_fg. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### boiling_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the boiling number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: q, mass_flux, h_fg. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### schmidt_u

**In plain words:** Calculates the schmidt number with input standard deviations.

**Inputs:** Measured inputs nu, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### schmidt_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the schmidt number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: nu, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### sherwood_u

**In plain words:** Calculates the sherwood number with input standard deviations.

**Inputs:** Measured inputs hm, l, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### sherwood_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the sherwood number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### lewis_u

**In plain words:** Calculates the lewis number with input standard deviations.

**Inputs:** Measured inputs alpha, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### lewis_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the lewis number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: alpha, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### mass_peclet_u

**In plain words:** Calculates the mass peclet number with input standard deviations.

**Inputs:** Measured inputs v, l, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### mass_peclet_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass peclet number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: v, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### damkohler_u

**In plain words:** Calculates the damkohler number with input standard deviations.

**Inputs:** Measured inputs k, l, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: k, l, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### damkohler_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the damkohler number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: k, l, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### thiele_modulus_u

**In plain words:** Calculates the thiele modulus number with input standard deviations.

**Inputs:** Measured inputs l, k, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: l, k, d. At k = 0 the slope is infinite: the output is unavailable when k has a standard deviation above 0, and the reason names k. There are no formula jumps in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### thiele_modulus_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the thiele modulus number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: l, k, d. At k = 0 the slope is infinite: the output is unavailable when k has a standard deviation above 0, and the reason names k. There are no formula jumps in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### mass_stanton_u

**In plain words:** Calculates the mass stanton number with input standard deviations.

**Inputs:** Measured inputs hm, v in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### mass_stanton_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass stanton number.

**Inputs:** Arrays of 2 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, v. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### mass_biot_u

**In plain words:** Calculates the mass biot number with input standard deviations.

**Inputs:** Measured inputs hm, l, d in plain argument order and coherent units.

**Result:** Plain nominal value and propagated standard deviation. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### mass_biot_propagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass biot number.

**Inputs:** Arrays of 3 values and standard deviations in plain argument order; optional correlation matrix.

**Result:** Plain nominal value and propagated standard deviation, plus the full gradient. NearLimit names the first input whose two-sigma interval reaches its domain boundary: hm, l, d. There are no formula jumps or corners in the valid domain.

**It fails when:** The plain call fails, a standard deviation is negative or nonfinite, or a required slope or output uncertainty is not finite. Correlations must be finite, symmetric, positive semidefinite and have diagonal 1.

**Method:** Exact partial derivatives of the defining product and the covariance quadratic form. f32 uncertainty arithmetic uses f64 and rounds once.

### Measured::new

**In plain words:** Checks a standard deviation and stores it with a nominal value.

**Inputs:** A nominal value and, for new, a standard deviation in the same unit.

**Result:** A measured input or its requested component.

**It fails when:** Only new can fail: standard deviation is negative, infinite or NaN. Nominal validation belongs to the receiving function.

**Method:** Store or read the value without numerical transformation.

### Measured::exact

**In plain words:** Marks a nominal input as having zero standard deviation.

**Inputs:** A nominal value and, for new, a standard deviation in the same unit.

**Result:** A measured input or its requested component.

**It fails when:** Only new can fail: standard deviation is negative, infinite or NaN. Nominal validation belongs to the receiving function.

**Method:** Store or read the value without numerical transformation.

### Measured::value

**In plain words:** Reads the nominal value of a measured input.

**Inputs:** A nominal value and, for new, a standard deviation in the same unit.

**Result:** A measured input or its requested component.

**It fails when:** Only new can fail: standard deviation is negative, infinite or NaN. Nominal validation belongs to the receiving function.

**Method:** Store or read the value without numerical transformation.

### Measured::std_dev

**In plain words:** Reads the standard deviation of a measured input.

**Inputs:** A nominal value and, for new, a standard deviation in the same unit.

**Result:** A measured input or its requested component.

**It fails when:** Only new can fail: standard deviation is negative, infinite or NaN. Nominal validation belongs to the receiving function.

**Method:** Store or read the value without numerical transformation.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Ada exact API names

The [Ada exact operations](../../ada/README.md) page lists the calls for
`dimension_product`, `dimension_quotient`, `dimension_power`, `echelon_form`,
`rational_new`, `rational_checked_add`, `rational_checked_sub`,
`rational_checked_mul`, `rational_checked_div`, `rational_checked_neg` and
`catalog_len`, including their checked integer ranges and error results.
