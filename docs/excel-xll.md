# Excel XLL

## Argument errors

For numeric domain errors, the first invalid argument in signature order is reported,
even when a numerator is zero. All arguments must pass validation before evaluation.
The worksheet shows the mapped Excel error value; it does not expose argument detail.

## Install

The XLL supports **64-bit Excel for Windows desktop only**. It is not signed and
not published. The add-in is never code-signed. No release,
installer or certificate is supplied.

1. Build the XLL (see Technical notes at the end of this page), then copy `ricemath_dimensional.xll` to a trusted
   folder on the Windows desktop host. Keep the file in that location.
2. The add-in is never signed. For a downloaded file, right-click the XLL,
   select **Properties**, tick **Unblock**, then select **Apply** and **OK** before
   adding it to Excel. If Unblock is absent, Windows has not exposed a download
   block for that file.
3. In 64-bit Excel, open **File > Options > Add-ins**. Select **Excel Add-ins** in
   the Manage list, select **Go**, then **Browse** to the copied XLL. Tick the
   add-in and select **OK**. Unload the Office.js version before using these names.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. You
   check the file's origin and follow the host's security policy before
   allowing it. Managed policy may prevent loading an unsigned XLL; ask the
   administrator in that case. Do not disable global security controls.
5. Try `=DIMENSIONAL.REYNOLDS(2,3,4,2)`. To unload, clear its checkbox in the
   Excel Add-ins dialog before moving or replacing the file.

## Which route

Use the [Office.js add-in](excel.md) where it is available: Excel on the web, Mac
and Windows. Use the XLL for Windows desktop when you need no web server or want
less call overhead on large sheets. The native route can be faster on large
sheets; no benchmark guarantee is made. Both routes register the same names,
`DIMENSIONAL.<ID>`: **load only one** to avoid name conflicts.

## Functions

All numeric calls use double precision (`f64`); there is no `f32` selector.
Use coherent units: the SI units below describe inputs, with no unit conversion,
material property data or correlations. Named-number results are dimensionless.
All example numbers are test numbers, not material properties.

Arguments are in call order. `vars` is an Excel range or array with seven
integer exponents per variable, in M, L, T, I, Θ, N, J order. Supply 1–16
variables, with each exponent within ±16. The XLL flattens numeric ranges row by
row, so preserve that order. Indices are zero-based, with no physical units.
Safe integers have magnitude at most 9007199254740991; i32 exponents range from
-2147483648 to 2147483647 where the function accepts full dimension values.

| Excel name | Arguments: units and ranges | C function |
| --- | --- | --- |
| `DIMENSIONAL.CATALOG` | None. | `rm_dimensional_catalog_len` |
| `DIMENSIONAL.FIND` | `symbol`: Case-sensitive catalog symbol (unitless; exact match, including spaces). | `rm_dimensional_find` |
| `DIMENSIONAL.GRASHOF` | `g`: Gravity (m/s²; finite, greater than 0).; `beta`: Expansion coefficient (K⁻¹; finite, any sign or zero).; `dt`: Temperature difference (K; finite, any sign or zero).; `l`: Length (m; finite, greater than 0).; `nu`: Kinematic viscosity (m²/s; finite, greater than 0). | `rm_dimensional_grashof` |
| `DIMENSIONAL.RAYLEIGH` | `g`: Gravity (m/s²; finite, greater than 0).; `beta`: Expansion coefficient (K⁻¹; finite, any sign or zero).; `dt`: Temperature difference (K; finite, any sign or zero).; `l`: Length (m; finite, greater than 0).; `nu`: Kinematic viscosity (m²/s; finite, greater than 0).; `alpha`: Thermal diffusivity (m²/s; finite, greater than 0). | `rm_dimensional_rayleigh` |
| `DIMENSIONAL.RICHARDSON` | `g`: Gravity (m/s²; finite, greater than 0).; `beta`: Expansion coefficient (K⁻¹; finite, any sign or zero).; `dt`: Temperature difference (K; finite, any sign or zero).; `l`: Length (m; finite, greater than 0).; `v`: Speed (m/s; finite, greater than 0). | `rm_dimensional_richardson` |
| `DIMENSIONAL.ECKERT` | `v`: Speed (m/s; finite, not negative).; `cp`: Specific heat (J/(kg K); finite, greater than 0).; `dt`: Temperature difference (K; finite, any sign, not 0). | `rm_dimensional_eckert` |
| `DIMENSIONAL.REYNOLDS` | `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0). | `rm_dimensional_reynolds` |
| `DIMENSIONAL.REYNOLDS_KINEMATIC` | `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0).; `nu`: Kinematic viscosity (m²/s; finite, greater than 0). | `rm_dimensional_reynolds_kinematic` |
| `DIMENSIONAL.MACH` | `v`: Speed (m/s; finite, not negative).; `c`: Sound speed (m/s; finite, greater than 0). | `rm_dimensional_mach` |
| `DIMENSIONAL.FROUDE` | `v`: Speed (m/s; finite, not negative).; `g`: Gravity (m/s²; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `rm_dimensional_froude` |
| `DIMENSIONAL.EULER` | `dp`: Pressure difference (Pa; finite, any sign or zero).; `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, greater than 0). | `rm_dimensional_euler` |
| `DIMENSIONAL.STROUHAL` | `f`: Oscillation frequency (Hz; finite, not negative).; `l`: Length (m; finite, greater than 0).; `v`: Speed (m/s; finite, greater than 0). | `rm_dimensional_strouhal` |
| `DIMENSIONAL.KNUDSEN` | `lambda`: Mean free path (m; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `rm_dimensional_knudsen` |
| `DIMENSIONAL.WEBER` | `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0).; `sigma`: Surface tension (N/m; finite, greater than 0). | `rm_dimensional_weber` |
| `DIMENSIONAL.CAPILLARY` | `mu`: Dynamic viscosity (Pa s; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `sigma`: Surface tension (N/m; finite, greater than 0). | `rm_dimensional_capillary` |
| `DIMENSIONAL.BOND` | `drho`: Density difference (kg/m³; finite, any sign or zero).; `g`: Gravity (m/s²; finite, greater than 0).; `l`: Length (m; finite, greater than 0).; `sigma`: Surface tension (N/m; finite, greater than 0). | `rm_dimensional_bond` |
| `DIMENSIONAL.ARCHIMEDES` | `rho`: Density (kg/m³; finite, greater than 0).; `drho`: Density difference (kg/m³; finite, any sign or zero).; `g`: Gravity (m/s²; finite, greater than 0).; `l`: Length (m; finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0). | `rm_dimensional_archimedes` |
| `DIMENSIONAL.GALILEI` | `g`: Gravity (m/s²; finite, greater than 0).; `l`: Length (m; finite, greater than 0).; `nu`: Kinematic viscosity (m²/s; finite, greater than 0). | `rm_dimensional_galilei` |
| `DIMENSIONAL.MORTON` | `g`: Gravity (m/s²; finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, not negative).; `drho`: Density difference (kg/m³; finite, any sign or zero).; `rho`: Density (kg/m³; finite, greater than 0).; `sigma`: Surface tension (N/m; finite, greater than 0). | `rm_dimensional_morton` |
| `DIMENSIONAL.OHNESORGE` | `mu`: Dynamic viscosity (Pa s; finite, not negative).; `rho`: Density (kg/m³; finite, greater than 0).; `sigma`: Surface tension (N/m; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `rm_dimensional_ohnesorge` |
| `DIMENSIONAL.DEAN` | `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `d`: Pipe diameter (m; finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0).; `dc`: Coil diameter (m; finite, greater than 0). | `rm_dimensional_dean` |
| `DIMENSIONAL.ROSSBY` | `v`: Speed (m/s; finite, not negative).; `f`: Coriolis parameter (rad/s; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `rm_dimensional_rossby` |
| `DIMENSIONAL.EKMAN` | `nu`: Kinematic viscosity (m²/s; finite, not negative).; `f`: Coriolis parameter (rad/s; finite, greater than 0).; `l`: Length (m; finite, greater than 0). | `rm_dimensional_ekman` |
| `DIMENSIONAL.CAUCHY` | `rho`: Density (kg/m³; finite, greater than 0).; `v`: Speed (m/s; finite, not negative).; `k_bulk`: Bulk modulus (Pa; finite, greater than 0). | `rm_dimensional_cauchy` |
| `DIMENSIONAL.STOKES_NUMBER` | `tau`: Particle relaxation time (s; finite, not negative).; `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0). | `rm_dimensional_stokes_number` |
| `DIMENSIONAL.HARTMANN` | `b`: Magnetic flux density (T; finite, not negative).; `l`: Length (m; finite, greater than 0).; `sigma_e`: Electrical conductivity (S/m; finite, not negative).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0). | `rm_dimensional_hartmann` |
| `DIMENSIONAL.PRANDTL` | `cp`: Specific heat (J/(kg K); finite, greater than 0).; `mu`: Dynamic viscosity (Pa s; finite, greater than 0).; `k`: Thermal conductivity (W/(m K); finite, greater than 0). | `rm_dimensional_prandtl` |
| `DIMENSIONAL.NUSSELT` | `h`: Heat transfer coefficient (W/(m² K); finite, not negative).; `l`: Length (m; finite, greater than 0).; `k`: Thermal conductivity (W/(m K); finite, greater than 0). | `rm_dimensional_nusselt` |
| `DIMENSIONAL.BIOT` | `h`: Heat transfer coefficient (W/(m² K); finite, not negative).; `l`: Length (m; finite, greater than 0).; `k`: Thermal conductivity (W/(m K); finite, greater than 0). | `rm_dimensional_biot` |
| `DIMENSIONAL.PECLET` | `v`: Speed (m/s; finite, not negative).; `l`: Length (m; finite, greater than 0).; `alpha`: Thermal diffusivity (m²/s; finite, greater than 0). | `rm_dimensional_peclet` |
| `DIMENSIONAL.STANTON` | `h`: Heat transfer coefficient (W/(m² K)); finite, not negative.; `rho`: Density (kg/m³); finite, greater than 0.; `v`: Speed (m/s); finite, greater than 0.; `cp`: Specific heat (J/(kg K)); finite, greater than 0. | `rm_dimensional_stanton` |
| `DIMENSIONAL.FOURIER` | `alpha`: Thermal diffusivity (m²/s); finite, greater than 0.; `t`: Time (s); finite, not negative.; `l`: Length (m); finite, greater than 0. | `rm_dimensional_fourier` |
| `DIMENSIONAL.JAKOB` | `cp`: Specific heat (J/(kg K)); finite, greater than 0.; `dt`: Temperature difference (K); finite, any sign.; `h_fg`: Vaporization latent heat (J/kg); finite, greater than 0. | `rm_dimensional_jakob` |
| `DIMENSIONAL.STEFAN` | `cp`: Specific heat (J/(kg K)); finite, greater than 0.; `dt`: Temperature difference (K); finite, any sign.; `l_f`: Melting latent heat (J/kg); finite, greater than 0. | `rm_dimensional_stefan` |
| `DIMENSIONAL.GRAETZ` | `v`: Speed (m/s); finite, not negative.; `d`: Diameter (m); finite, greater than 0.; `x`: Entrance distance (m); finite, greater than 0.; `alpha`: Thermal diffusivity (m²/s); finite, greater than 0. | `rm_dimensional_graetz` |
| `DIMENSIONAL.BOILING` | `q`: Heat flux (W/m²); finite, not negative.; `mass_flux`: Mass flux (kg/(m² s)); finite, greater than 0.; `h_fg`: Vaporization latent heat (J/kg); finite, greater than 0. | `rm_dimensional_boiling` |
| `DIMENSIONAL.SCHMIDT` | `nu`: Kinematic viscosity (m²/s); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `rm_dimensional_schmidt` |
| `DIMENSIONAL.SHERWOOD` | `hm`: Mass transfer coefficient (m/s); finite, not negative.; `l`: Length (m); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `rm_dimensional_sherwood` |
| `DIMENSIONAL.LEWIS` | `alpha`: Thermal diffusivity (m²/s); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `rm_dimensional_lewis` |
| `DIMENSIONAL.MASS_PECLET` | `v`: Speed (m/s); finite, not negative.; `l`: Length (m); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `rm_dimensional_mass_peclet` |
| `DIMENSIONAL.DAMKOHLER` | `k`: Reaction rate (s⁻¹); finite, not negative.; `l`: Length (m); finite, greater than 0.; `v`: Speed (m/s); finite, greater than 0. | `rm_dimensional_damkohler` |
| `DIMENSIONAL.THIELE_MODULUS` | `l`: Length (m); finite, not negative.; `k`: Reaction rate (s⁻¹); finite, not negative.; `d`: Diffusivity (m²/s); finite, greater than 0. | `rm_dimensional_thiele_modulus` |
| `DIMENSIONAL.MASS_STANTON` | `hm`: Mass transfer coefficient (m/s); finite, not negative.; `v`: Speed (m/s); finite, greater than 0. | `rm_dimensional_mass_stanton` |
| `DIMENSIONAL.MASS_BIOT` | `hm`: Mass transfer coefficient (m/s); finite, not negative.; `l`: Length (m); finite, greater than 0.; `d`: Diffusivity (m²/s); finite, greater than 0. | `rm_dimensional_mass_biot` |
| `DIMENSIONAL.DIMENSION_PRODUCT` | Two dimensions, each seven i32 SI exponents; returns their seven product exponents. | `rm_dimensional_dimension_product` |
| `DIMENSIONAL.DIMENSION_QUOTIENT` | Two dimensions, each seven i32 SI exponents; returns their seven quotient exponents. | `rm_dimensional_dimension_quotient` |
| `DIMENSIONAL.DIMENSION_POWER` | Seven i32 SI exponents and one i32 power; returns seven exponents. | `rm_dimensional_dimension_power` |
| `DIMENSIONAL.ECHELON_FORM` | 1–16 dimensions, each seven integer exponents in ±16; returns rank, variable count, seven zero-based pivots (-1 when unused), then seven matrix rows as numerator,denominator pairs for each variable. | `rm_dimensional_echelon_form` |
| `DIMENSIONAL.RATIONAL_NEW` | Integer numerator and nonzero denominator; returns a reduced numerator,denominator pair. | `rm_dimensional_rational_new` |
| `DIMENSIONAL.RATIONAL_CHECKED_NEG` | A numerator,denominator pair; returns its reduced negation. | `rm_dimensional_rational_checked_neg` |
| `DIMENSIONAL.RATIONAL_CHECKED_ADD` | Two numerator,denominator pairs; returns their reduced sum. | `rm_dimensional_rational_checked_add` |
| `DIMENSIONAL.RATIONAL_CHECKED_SUB` | Two numerator,denominator pairs; returns their reduced difference. | `rm_dimensional_rational_checked_sub` |
| `DIMENSIONAL.RATIONAL_CHECKED_MUL` | Two numerator,denominator pairs; returns their reduced product. | `rm_dimensional_rational_checked_mul` |
| `DIMENSIONAL.RATIONAL_CHECKED_DIV` | Two numerator,denominator pairs; returns their reduced quotient (nonzero divisor). | `rm_dimensional_rational_checked_div` |
| `DIMENSIONAL.VERSION` | No arguments; returns the C library version text. | `rm_dimensional_version` |
| `DIMENSIONAL.RANK` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16). | `rm_dimensional_rank` |
| `DIMENSIONAL.PRODUCT_DIMENSION` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).; `exponents`: Integer powers (unitless; safe integers), one per variable, row by row. | `rm_dimensional_product_dimension` |
| `DIMENSIONAL.FORMAT_DIMENSION` | `d`: One row of seven i32 exponents, M, L, T, I, Θ, N, J (unitless).; `buf`: UTF-8 byte capacity (unitless integer 0–1024); excludes the final zero byte; must fit text. | `rm_dimensional_format_dimension` |
| `DIMENSIONAL.PARSE_DIMENSION` | `text`: Dimension grammar M L T I Θ N J, alias Theta, signed i32 powers (unitless). | `rm_dimensional_parse_dimension` |
| `DIMENSIONAL.NULLSPACE_BASIS` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16). | `rm_dimensional_nullspace_basis` |
| `DIMENSIONAL.DEFAULT_REPEATING` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16). | `rm_dimensional_default_repeating` |
| `DIMENSIONAL.REPEATING_BY_PREFERENCE` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).; `order`: Permutation of zero-based variable indices (unitless integers), row by row. | `rm_dimensional_repeating_by_preference` |
| `DIMENSIONAL.IS_REPEATING_SET` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).; `repeating`: Distinct zero-based indices below variable count (unitless integers), row by row. | `rm_dimensional_is_repeating_set` |
| `DIMENSIONAL.PI_GROUPS` | `vars`: 1–16 rows of seven integer exponents M, L, T, I, Θ, N, J (unitless; ±16).; `repeating`: Independent rank-size set of distinct zero-based variable indices (unitless integers). | `rm_dimensional_pi_groups` |
| `DIMENSIONAL.PI_VALUE` | `group`: 1–16 numerator, denominator pairs; half-integers within ±16 (unitless).; `values`: Positive finite coherent values in group order, row by row. | `rm_dimensional_pi_value` |
| `DIMENSIONAL.PROTOTYPE_VALUE` | `group`: 1–16 numerator, denominator pairs; half-integers within ±16 (unitless).; `model`: Positive finite coherent model values in group order, row by row.; `prototype`: Positive finite prototype values in group order, row by row.; `unknown`: Zero-based integer index of exponent 1 or -1 (unitless). | `rm_dimensional_prototype_value` |

`CATALOG` returns the count; `FIND` returns a zero-based catalog index, not the
catalog record. `RANK` returns a count and `IS_REPEATING_SET` returns numeric 0 or 1.
`FORMAT_DIMENSION` returns text; `PARSE_DIMENSION` and `PRODUCT_DIMENSION` return
seven exponents. All array outputs spill into **one worksheet row**. A nullspace
basis is flattened vector by vector; `PI_GROUPS` is flattened group by group,
with alternating numerator and denominator for each variable. Repeating-set
selectors return a row of indices. A rank with no free variables yields an empty
basis. Reserve empty cells for spills.

`PI_VALUE` and `PROTOTYPE_VALUE` take flattened numerator/denominator pairs;
exponents must be integers or half-integers within ±16. Model and prototype
values must be positive and finite, including a positive placeholder for the
unknown. `PROTOTYPE_VALUE` returns the unknown's unit. Denominators must be
nonzero; no Excel enum selector chooses precision or units.

The interoperability enum numbers are `xltypeNum=1`, `xltypeStr=2`,
`xltypeErr=16`, `xltypeMulti=64`, `xltypeInt=2048`, `xlerrValue=15`,
`xlerrNum=36`, `xlretSuccess=0`, `xlSpecial=16384`, `xlFree=16384`,
`xlCoerce=16386`, `xlGetName=16393` and `xlfRegister=149`. These are ABI constants,
not worksheet arguments. C error kinds are 0 success, 1 invalid input,
2 no value, 3 null pointer, 4 panic and 5 unknown error; see [C errors](c-api.md).

## Errors

`#NUM!` reports invalid input or a result that cannot be represented: examples
include nonfinite arguments, zero viscosity, malformed ranges or dimension text,
unknown symbols and invalid repeating sets. `#VALUE!` reports other C boundary
failures, including null-pointer, panic and unknown-error kinds. The cell carries
an Excel error value, without the Office.js hover detail. Check argument units,
order and range before retrying.

## The declarations

[The ABI header](../excel-xll/src/xll_abi.h) contains original interoperability
text based on facts in the public Excel C API reference recorded in
[PROVENANCE.md](../PROVENANCE.md). No Microsoft SDK file is in the tree or fetched
by the build; no SDK source is copied. These declarations use the repository's
MIT OR Apache-2.0 licence, not an SDK licence.

Compile-time size checks pin 64-bit pointers, two-byte Windows wide characters,
the 24-byte offset of `XLOPER12.xltype` and its 32-byte total size. They protect
the layout used by the callbacks. Registrations use `Q` for XLOPER12 arguments
and results, `B` for doubles and `$` for thread-safe calls. Results and spill
storage are private to the calling thread.

## Example

The harness calls three exported UDFs from different modules (flow, heat and
mass), then checks a `#NUM!` case. Numeric results use 12 significant digits.
The formulas use test numbers in coherent SI units, not property data.

<!-- expected output of the XLL harness example -->
```text
=DIMENSIONAL.REYNOLDS(2,3,4,2) | 12.0000000000
=DIMENSIONAL.NUSSELT(10,2,4) | 5.00000000000
=DIMENSIONAL.SCHMIDT(2,3) | 0.666666666667
=DIMENSIONAL.REYNOLDS(2,3,4,0) | #NUM!
```

## Uncertainty

Existing formulas do not change. Each of the 42 functions that take measured numbers has a twin with `_U`
at the end of its name, for example `=DIMENSIONAL.REYNOLDS_U(2,3,4,2,0.01,0.01,0.01,0.01)`. The same name
cannot work, because one cell holds one number.

| Plain | With standard deviations |
|---|---|
| `=DIMENSIONAL.REYNOLDS(2,3,4,2)` | `=DIMENSIONAL.REYNOLDS_U(2,3,4,2,0.01,0.01,0.01,0.01)` |

- The arguments are the inputs in the order of the plain function, then one standard deviation for each input
  in the same order. An empty standard deviation cell counts as 0.
- The result is a row of three cells: value, std_dev, note. The value is the number that the plain formula gives.
- The note cell is empty, or it reads `near_limit: <input>`.
- An output without a linear uncertainty gives `#N/A` in the first two cells and the reason in the note cell.
- A standard deviation that is negative, infinite or not a number gives `#NUM!`, the error of a bad input.
  An XLL error cell cannot carry text, so the reason is not shown.

The harness compares each `_U` function with `tests/data/uncertain_reference.tsv`.

## Technical notes

### Build

Run from the repository root, with mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target and Wine installed:

```sh
nice -n 10 tools/gate.sh
```

The gate uses offline, locked Cargo builds with two jobs. Its XLL static-library
commands are:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-dimensional-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-dimensional-capi --lib --crate-type staticlib -- --print native-static-libs
```

It links `excel-xll/src/xll.c` with the C static library and its native system
libraries using mingw-w64. Output: `target/xll/ricemath_dimensional.xll`.
The harness is `target/xll/harness.exe`. Missing optional tools produce SKIPPED
steps; a complete XLL validation needs the tools above plus clang-tidy and
cppcheck. A successful full gate ends with `GATE GREEN`.
There is no signing step or certificate placeholder in the build.

### Lint and tests

The gate compiles the XLL and harness with these gcc flags, plus `-fanalyzer`,
`-static-libgcc` and `-Wl,--gc-sections`:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src
```

The XLL adds `-shared`; the harness adds `-Wl,--export-all-symbols` to expose its
Excel callback stub. clang-tidy uses `excel-xll/.clang-tidy`, warnings as errors,
the Windows GNU target and mingw headers. cppcheck uses `--platform=win64`,
`--library=windows`, `--enable=warning,style,performance,portability`,
`--error-exitcode=1`, `--inline-suppr` and `--std=c11`.
Exceptions use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The Wine harness checks registration names and signatures, all exported UDFs,
malformed inputs and fixture replay against independently generated expected
results. It also includes `excel-xll/tests/docs.c`: each registered name must
appear once in this function table, and the example block must match exported
UDF results line by line. It reports the first differing example line, including
the document and harness values. A missing document fails the check.

The gate generates the replay file and runs the harness from the repository
root with a private Wine prefix at `target/xll/wine`, a runtime directory at
`target/xll/runtime`, and `WINEDLLOVERRIDES="mscoree,mshtml="` to disable those DLLs:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-dimensional-wasm --example fixture_results > target/xll/fixture_results.tsv
XDG_RUNTIME_DIR="$PWD/target/xll/runtime" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_dimensional.xll target/xll/fixture_results.tsv tests/data/uncertain_reference.tsv
```

Exact rational inputs and outputs use integers between −9007199254740991 and
9007199254740991. Fractional, nonfinite, or larger input cells give `#NUM!`.
A result outside that range also gives `#NUM!`, so integer rounding is never silent.
Dimension operations accept the full i32 exponent range; overflow gives `#NUM!`.
All arrays are flattened row by row, using the same spill convention as pi groups.
