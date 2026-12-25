# Choose a dimensional analysis function

Find the Rust function for Buckingham pi groups, SI dimension notation or named dimensionless numbers such as Reynolds, Nusselt and Schmidt; numeric number results have unit 1.

## What you can compute

These pages follow the task groups in the [README](../../README.md).

- [Find Buckingham pi groups from repeating variables](buckingham-pi-groups.md): Derive exact rational powers with chosen or default repeating variables.
- [Compute dimension matrix rank and integer nullspace](dimension-matrix-rank-and-nullspace.md): Count independent dimensions and obtain primitive integer powers for dimensionless products.
- [Format and parse SI base dimensions](format-and-parse-dimensions.md): Read and write mass, length, time and other base dimension exponents.
- [Compute Reynolds, Mach, Froude and fluid force numbers](reynolds-mach-and-flow-numbers.md): Evaluate flow and fluid force definitions from coherent inputs.
- [Compute heat transfer and convection numbers](heat-transfer-and-convection-numbers.md): Evaluate heat transport, thermal diffusion and buoyancy definitions.
- [Compute mass transfer dimensionless numbers](mass-transfer-dimensionless-numbers.md): Evaluate momentum, thermal and mass diffusion ratios and mass transport numbers.
- [Look up dimensionless number definitions and factors](lookup-dimensionless-number-definitions.md): Find exact symbols, formulas and dimensions of input factors.
- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a standard deviation for each input and read the standard deviation of the result. Plain calls do not change.

## Which function do I need?

| Question or search words | Functions | Page |
|---|---|---|
| How do I derive Buckingham π groups or choose repeating variables? | `default_repeating`, `pi_groups` | [Buckingham pi groups](buckingham-pi-groups.md) |
| How many independent dimensions or dimensionless groups exist? How do I find an integer kernel or null space? | `rank`, `nullspace_basis` | [Rank and nullspace](dimension-matrix-rank-and-nullspace.md) |
| Is a product of powers dimensionless? | `product_dimension` | [Check integer powers](dimension-matrix-rank-and-nullspace.md) |
| How do I parse pressure dimensions or print SI base exponents, Theta or Θ? | `parse_dimension`, `format_dimension` | [Dimension notation](format-and-parse-dimensions.md) |
| How do I compute Re with dynamic or kinematic viscosity? | `reynolds`, `reynolds_kinematic` | [Reynolds number](reynolds-mach-and-flow-numbers.md) |
| How do I compare speed with sound or gravity, or normalize pressure drop? | `mach`, `froude`, `euler` | [Flow numbers](reynolds-mach-and-flow-numbers.md) |
| How do I compute Strouhal, mean-free-path ratio, Weber, capillary or Bond? | `strouhal`, `knudsen`, `weber`, `capillary`, `bond` | [Fluid force numbers](reynolds-mach-and-flow-numbers.md) |
| How do I compute Pr, Nu, Bi, heat Peclet or Péclet, Stanton or Fourier? | `prandtl`, `nusselt`, `biot`, `peclet`, `stanton`, `fourier` | [Heat transfer](heat-transfer-and-convection-numbers.md) |
| How do I compute natural or free convection, buoyancy or heating by flow? | `grashof`, `rayleigh`, `richardson`, `eckert` | [Convection numbers](heat-transfer-and-convection-numbers.md) |
| How do I compute Schmidt, Sherwood, Lewis or mass Peclet (Pe_m)? | `schmidt`, `sherwood`, `lewis`, `mass_peclet` | [Mass transfer](mass-transfer-dimensionless-numbers.md) |
| What does a symbol mean? Is St Stanton or Strouhal? What are the factors and powers? | `find`, `catalog` | [Definition lookup](lookup-dimensionless-number-definitions.md) |

All README task groups have pages. Use one coherent unit system; the crate does not convert units or supply property data or heat transfer correlations. Each task page gives inputs, errors, measured validation results and an executable example.
