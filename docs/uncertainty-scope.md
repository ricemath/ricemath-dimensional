# Uncertainty scope

**Languages:** [Rust](https://github.com/ricemath/ricemath-dimensional/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dimensional/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dimensional/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dimensional/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dimensional/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dimensional/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/pages/under-construction.md#vb)

Real scalar inputs can carry uncertainty in a future API. Plain calls keep their
current signatures and results. This table covers the public Rust API; root
re-exports refer to the same function. C scalar twins follow the Rust decisions.

## Reading the limits and seams

Every scalar input must be finite. The limits below apply to both f64 and f32.
A finite output is required; overflow returns NoValue. Underflow and rounding
are shared floating-point limits, rather than changes of physical regime.
There are no table rows, clamps, empirical regimes or piecewise correlations.
The scaled method changes its binary representation at powers of two and at
odd exponents before a square root; its real value and derivatives agree on
both sides. For every such representation seam the ideal step is 0 and
each partial slope is p*y/x (p is the net factor power, halved for sqrt).
These representation seams meet the corner threshold and have smooth slopes.

Zero seams below use all other inputs equal to 1 in coherent test units.
Slopes are left/right derivatives with respect to the named input. An invalid
side has no API value or slope; it is never silently extended. Positive-only
boundaries at zero are excluded, with no valid two-sided comparison.
For a typical expected output std_dev of 0.01 in these normalized test cases,
the corner/jump threshold is 0.0001 (1 percent). A zero step meets the corner
threshold; equal finite slopes further identify a smooth seam. A vertical
tangent needs special treatment even though the value is continuous.
The excluded Eckert pole has no finite step and cannot be propagated across.
No universal caller std_dev is assumed outside these illustrative test cases.

## Public function decisions

| Function | Decision | Input limits | Defining product | Seams: step, slopes and result |
|---|---|---|---|---|
| `catalog::catalog` | out: takes or returns arrays/slices | — | — | — |
| `catalog::find` | out: catalog lookup helper | — | — | — |
| `convection::eckert` | in scope | v >= 0; cp > 0; dt any sign; dt != 0 | `(v * v) / (cp * dt)` | v=0: step 0.0, slopes outside domain/0.0; domain boundary; no formula seam; dt=0: excluded pole; limits -inf/+inf, slopes -inf/-inf; jump (no finite step) |
| `convection::grashof` | in scope | g > 0; beta any sign; dt any sign; l > 0; nu > 0 | `(g * beta * dt * l * l * l) / (nu * nu)` | beta=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam; dt=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam |
| `convection::rayleigh` | in scope | g > 0; beta any sign; dt any sign; l > 0; nu > 0; alpha > 0 | `(g * beta * dt * l * l * l) / (nu * alpha)` | beta=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam; dt=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam |
| `convection::richardson` | in scope | g > 0; beta any sign; dt any sign; l > 0; v > 0 | `(g * beta * dt * l) / (v * v)` | beta=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam; dt=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam |
| `dimension::Dimension::is_dimensionless` | out: exact or integer operation | — | — | — |
| `dimension::Dimension::new` | out: exact or integer operation | — | — | — |
| `dimension::Dimension::power` | out: exact or integer operation | — | — | — |
| `dimension::Dimension::product` | out: exact or integer operation | — | — | — |
| `dimension::Dimension::quotient` | out: exact or integer operation | — | — | — |
| `float::Float::abs` | out: float implementation helper | — | — | — |
| `float::Float::frexp` | out: float implementation helper | — | — | — |
| `float::Float::from_f64` | out: float implementation helper | — | — | — |
| `float::Float::is_finite` | out: float implementation helper | — | — | — |
| `float::Float::ldexp` | out: float implementation helper | — | — | — |
| `float::Float::sqrt` | out: float implementation helper | — | — | — |
| `float::Float::to_f64` | out: float implementation helper | — | — | — |
| `flow::euler` | in scope | dp any sign; rho > 0; v > 0 | `(dp) / (rho * v * v)` | dp=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam |
| `flow::froude` | in scope | v >= 0; g > 0; l > 0 | `sqrt((v * v) / (g * l))` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `flow::mach` | in scope | v >= 0; c > 0 | `(v) / (c)` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `flow::reynolds` | in scope | rho > 0; v >= 0; l > 0; mu > 0 | `(rho * v * l) / (mu)` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `flow::reynolds_kinematic` | in scope | v >= 0; l > 0; nu > 0 | `(v * l) / (nu)` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `forces::archimedes` | in scope | rho > 0; drho any sign; g > 0; l > 0; mu > 0 | `(rho * drho * g * l * l * l) / (mu * mu)` | drho=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam |
| `forces::bond` | in scope | drho any sign; g > 0; l > 0; sigma > 0 | `(drho * g * l * l) / (sigma)` | drho=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam |
| `forces::capillary` | in scope | mu > 0; v >= 0; sigma > 0 | `(mu * v) / (sigma)` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `forces::cauchy` | in scope | rho > 0; v >= 0; k_bulk > 0 | `(rho * v * v) / (k_bulk)` | v=0: step 0.0, slopes outside domain/0.0; domain boundary; no formula seam |
| `forces::dean` | in scope | rho > 0; v >= 0; d > 0; mu > 0; dc > 0 | `sqrt((rho * rho * v * v * d * d * d) / (mu * mu * dc))` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `forces::ekman` | in scope | nu >= 0; f > 0; l > 0 | `(nu) / (f * l * l)` | nu=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `forces::galilei` | in scope | g > 0; l > 0; nu > 0 | `(g * l * l * l) / (nu * nu)` | none in the valid domain |
| `forces::hartmann` | in scope | b >= 0; l > 0; sigma_e >= 0; mu > 0 | `sqrt((b * b * l * l * sigma_e) / (mu))` | b=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam; sigma_e=0: step 0.0, slopes outside domain/+inf; corner (vertical tangent; linear propagation fails) |
| `forces::knudsen` | in scope | lambda > 0; l > 0 | `(lambda) / (l)` | none in the valid domain |
| `forces::morton` | in scope | g > 0; mu >= 0; drho any sign; rho > 0; sigma > 0 | `(g * mu * mu * mu * mu * drho) / (rho * rho * sigma * sigma * sigma)` | mu=0: step 0.0, slopes outside domain/0.0; domain boundary; no formula seam; drho=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam |
| `forces::ohnesorge` | in scope | mu >= 0; rho > 0; sigma > 0; l > 0 | `sqrt((mu * mu) / (rho * sigma * l))` | mu=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `forces::rossby` | in scope | v >= 0; f > 0; l > 0 | `(v) / (f * l)` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `forces::stokes_number` | in scope | tau >= 0; v >= 0; l > 0 | `(tau * v) / (l)` | tau=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam; v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `forces::strouhal` | in scope | f >= 0; l > 0; v > 0 | `(f * l) / (v)` | f=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `forces::weber` | in scope | rho > 0; v >= 0; l > 0; sigma > 0 | `(rho * v * v * l) / (sigma)` | v=0: step 0.0, slopes outside domain/0.0; domain boundary; no formula seam |
| `heat::biot` | in scope | h >= 0; l > 0; k > 0 | `(h * l) / (k)` | h=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `heat::boiling` | in scope | q >= 0; mass_flux > 0; h_fg > 0 | `(q) / (mass_flux * h_fg)` | q=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `heat::fourier` | in scope | alpha > 0; t >= 0; l > 0 | `(alpha * t) / (l * l)` | t=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `heat::graetz` | in scope | v >= 0; d > 0; x > 0; alpha > 0 | `(v * d * d) / (x * alpha)` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `heat::jakob` | in scope | cp > 0; dt any sign; h_fg > 0 | `(cp * dt) / (h_fg)` | dt=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam |
| `heat::nusselt` | in scope | h >= 0; l > 0; k > 0 | `(h * l) / (k)` | h=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `heat::peclet` | in scope | v >= 0; l > 0; alpha > 0 | `(v * l) / (alpha)` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `heat::prandtl` | in scope | cp > 0; mu > 0; k > 0 | `(cp * mu) / (k)` | none in the valid domain |
| `heat::stanton` | in scope | h >= 0; rho > 0; v > 0; cp > 0 | `(h) / (rho * v * cp)` | h=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `heat::stefan` | in scope | cp > 0; dt any sign; l_f > 0 | `(cp * dt) / (l_f)` | dt=0: step 0.0, slopes 1.0/1.0; smooth zero crossing; no formula seam |
| `mass::damkohler` | in scope | k >= 0; l > 0; v > 0 | `(k * l) / (v)` | k=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `mass::lewis` | in scope | alpha > 0; d > 0 | `(alpha) / (d)` | none in the valid domain |
| `mass::mass_biot` | in scope | hm >= 0; l > 0; d > 0 | `(hm * l) / (d)` | hm=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `mass::mass_peclet` | in scope | v >= 0; l > 0; d > 0 | `(v * l) / (d)` | v=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `mass::mass_stanton` | in scope | hm >= 0; v > 0 | `(hm) / (v)` | hm=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `mass::schmidt` | in scope | nu > 0; d > 0 | `(nu) / (d)` | none in the valid domain |
| `mass::sherwood` | in scope | hm >= 0; l > 0; d > 0 | `(hm * l) / (d)` | hm=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam |
| `mass::thiele_modulus` | in scope | l >= 0; k >= 0; d > 0 | `sqrt((l * l * k) / (d))` | l=0: step 0.0, slopes outside domain/1.0; domain boundary; no formula seam; k=0: step 0.0, slopes outside domain/+inf; corner (vertical tangent; linear propagation fails) |
| `matrix::Echelon::entry` | out: exact or integer operation | — | — | — |
| `matrix::Echelon::new` | out: takes or returns arrays/slices | — | — | — |
| `matrix::Echelon::pivots` | out: takes or returns arrays/slices | — | — | — |
| `matrix::Echelon::rank` | out: exact or integer operation | — | — | — |
| `matrix::Echelon::variables` | out: exact or integer operation | — | — | — |
| `matrix::product_dimension` | out: takes or returns arrays/slices | — | — | — |
| `matrix::rank` | out: takes or returns arrays/slices | — | — | — |
| `notation::format_dimension` | out: takes or returns arrays/slices | — | — | — |
| `notation::parse_dimension` | out: text helper | — | — | — |
| `nullspace::nullspace_basis` | out: takes or returns arrays/slices | — | — | — |
| `pi::default_repeating` | out: takes or returns arrays/slices | — | — | — |
| `pi::is_repeating_set` | out: takes or returns arrays/slices | — | — | — |
| `pi::pi_groups` | out: takes or returns arrays/slices | — | — | — |
| `pi::pi_value` | out: takes or returns arrays/slices | — | — | — |
| `pi::prototype_value` | out: takes or returns arrays/slices | — | — | — |
| `pi::repeating_by_preference` | out: takes or returns arrays/slices | — | — | — |
| `rational::Rational::checked_add` | out: exact or integer operation | — | — | — |
| `rational::Rational::checked_div` | out: exact or integer operation | — | — | — |
| `rational::Rational::checked_mul` | out: exact or integer operation | — | — | — |
| `rational::Rational::checked_neg` | out: exact or integer operation | — | — | — |
| `rational::Rational::checked_sub` | out: exact or integer operation | — | — | — |
| `rational::Rational::denom` | out: exact or integer operation | — | — | — |
| `rational::Rational::from_int` | out: exact or integer operation | — | — | — |
| `rational::Rational::is_integer` | out: exact or integer operation | — | — | — |
| `rational::Rational::is_zero` | out: exact or integer operation | — | — | — |
| `rational::Rational::new` | out: exact or integer operation | — | — | — |
| `rational::Rational::numer` | out: exact or integer operation | — | — | — |
| `uncertain::exact` | out: optional uncertainty value helper | — | — | — |
| `uncertain::new` | out: optional uncertainty value helper | — | — | — |
| `uncertain::std_dev` | out: optional uncertainty value helper | — | — | — |
| `uncertain::value` | out: optional uncertainty value helper | — | — | — |

## Shared function descriptions

### biot

**In plain words:** Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.

### bond

**In plain words:** Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.

### bondpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the bond number.

### bondu

**In plain words:** Calculates the bond number with input standard deviations.

### capillary

**In plain words:** Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.

### capillarypropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the capillary number.

### capillaryu

**In plain words:** Calculates the capillary number with input standard deviations.

### catalog

**In plain words:** Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.

### defaultrepeating

**In plain words:** Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.

### archimedespropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the archimedes number.

### archimedesu

**In plain words:** Calculates the archimedes number with input standard deviations.

### galileipropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the galilei number.

### galileiu

**In plain words:** Calculates the galilei number with input standard deviations.

### mortonpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the morton number.

### mortonu

**In plain words:** Calculates the morton number with input standard deviations.

### ohnesorgepropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ohnesorge number.

### ohnesorgeu

**In plain words:** Calculates the ohnesorge number with input standard deviations.

### deanpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the dean number.

### deanu

**In plain words:** Calculates the dean number with input standard deviations.

### rossbypropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rossby number.

### rossbyu

**In plain words:** Calculates the rossby number with input standard deviations.

### ekmanpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the ekman number.

### ekmanu

**In plain words:** Calculates the ekman number with input standard deviations.

### cauchypropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the cauchy number.

### cauchyu

**In plain words:** Calculates the cauchy number with input standard deviations.

### stokesnumberpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stokes number number.

### stokesnumberu

**In plain words:** Calculates the stokes number number with input standard deviations.

### hartmannpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the hartmann number.

### hartmannu

**In plain words:** Calculates the hartmann number with input standard deviations.

### prandtlpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the prandtl number.

### prandtlu

**In plain words:** Calculates the prandtl number with input standard deviations.

### nusseltpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the nusselt number.

### nusseltu

**In plain words:** Calculates the nusselt number with input standard deviations.

### biotpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the biot number.

### biotu

**In plain words:** Calculates the biot number with input standard deviations.

### pecletpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the peclet number.

### pecletu

**In plain words:** Calculates the peclet number with input standard deviations.

### eckert

**In plain words:** Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.

### eckertpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the eckert number.

### eckertu

**In plain words:** Calculates the eckert number with input standard deviations.

### euler

**In plain words:** Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.

### eulerpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the euler number.

### euleru

**In plain words:** Calculates the euler number with input standard deviations.

### find

**In plain words:** Looks up the meaning of a named comparison number. Use it when you know its exact symbol.

### formatdimension

**In plain words:** Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.

### fourier

**In plain words:** Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.

### froude

**In plain words:** Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.

### froudepropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the froude number.

### froudeu

**In plain words:** Calculates the froude number with input standard deviations.

### grashof

**In plain words:** Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.

### grashofpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the grashof number.

### grashofu

**In plain words:** Calculates the grashof number with input standard deviations.

### knudsen

**In plain words:** Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.

### knudsenpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the knudsen number.

### knudsenu

**In plain words:** Calculates the knudsen number with input standard deviations.

### lewis

**In plain words:** Compares how fast heat spreads with how fast a substance spreads. Use it when heat and mixing occur together.

### mach

**In plain words:** Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.

### machpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mach number.

### machu

**In plain words:** Calculates the mach number with input standard deviations.

### masspeclet

**In plain words:** Compares transport by moving fluid with spreading of a substance by diffusion. Use it to compare mixing along a flow.

### nullspacebasis

**In plain words:** Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.

### nusselt

**In plain words:** Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.

### parsedimension

**In plain words:** Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.

### peclet

**In plain words:** Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.

### pigroups

**In plain words:** Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.

### prandtl

**In plain words:** Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.

### productdimension

**In plain words:** Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.

### rank

**In plain words:** Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.

### rayleigh

**In plain words:** Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.

### rayleighpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the rayleigh number.

### rayleighu

**In plain words:** Calculates the rayleigh number with input standard deviations.

### reynolds

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.

### reynoldskinematic

**In plain words:** Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.

### reynoldskinematicpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds kinematic number.

### reynoldskinematicu

**In plain words:** Calculates the reynolds kinematic number with input standard deviations.

### reynoldspropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the reynolds number.

### reynoldsu

**In plain words:** Calculates the reynolds number with input standard deviations.

### richardson

**In plain words:** Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.

### richardsonpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the richardson number.

### richardsonu

**In plain words:** Calculates the richardson number with input standard deviations.

### schmidt

**In plain words:** Compares how fast motion spreads with how fast a substance spreads. Use it to compare mixing processes.

### sherwood

**In plain words:** Compares substance transfer at a boundary with spreading by diffusion. Use it to compare transfer between a surface and a fluid.

### stanton

**In plain words:** Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.

### strouhal

**In plain words:** Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.

### strouhalpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the strouhal number.

### strouhalu

**In plain words:** Calculates the strouhal number with input standard deviations.

### weber

**In plain words:** Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.

### weberpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the weber number.

### weberu

**In plain words:** Calculates the weber number with input standard deviations.


### boilingpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the boiling number.

### boilingu

**In plain words:** Calculates the boiling number with input standard deviations.

### damkohlerpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the damkohler number.

### damkohleru

**In plain words:** Calculates the damkohler number with input standard deviations.

### fourierpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the fourier number.

### fourieru

**In plain words:** Calculates the fourier number with input standard deviations.

### graetzpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the graetz number.

### graetzu

**In plain words:** Calculates the graetz number with input standard deviations.

### jakobpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the jakob number.

### jakobu

**In plain words:** Calculates the jakob number with input standard deviations.

### lewispropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the lewis number.

### lewisu

**In plain words:** Calculates the lewis number with input standard deviations.

### massbiotpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass biot number.

### massbiotu

**In plain words:** Calculates the mass biot number with input standard deviations.

### masspecletpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass peclet number.

### masspecletu

**In plain words:** Calculates the mass peclet number with input standard deviations.

### massstantonpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the mass stanton number.

### massstantonu

**In plain words:** Calculates the mass stanton number with input standard deviations.

### schmidtpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the schmidt number.

### schmidtu

**In plain words:** Calculates the schmidt number with input standard deviations.

### sherwoodpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the sherwood number.

### sherwoodu

**In plain words:** Calculates the sherwood number with input standard deviations.

### stantonpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stanton number.

### stantonu

**In plain words:** Calculates the stanton number with input standard deviations.

### stefanpropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the stefan number.

### stefanu

**In plain words:** Calculates the stefan number with input standard deviations.

### thielemoduluspropagate

**In plain words:** Returns the full gradient and correlated uncertainty of the thiele modulus number.

### thielemodulusu

**In plain words:** Calculates the thiele modulus number with input standard deviations.

No batch, SIMD or callback functions are currently public. Array-based
pi_value and prototype_value remain excluded despite their scalar results.

## Release notes

This inventory records the plain API before uncertainty support.

## Technical notes

Generated with mpmath 1.3.0, mp.dps=50, from src/ validation and factors.
Regenerate with the command in tests/plain_api_unchanged.rs. The scope coverage
test reads the source declarations independently and rejects a missing decision.
Product and square-root formulas were read directly from src/flow.rs, forces.rs,
heat.rs, mass.rs, convection.rs and scaled.rs; no external formula source was read.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
