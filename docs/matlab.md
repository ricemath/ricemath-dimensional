# MATLAB and Octave functions

## Status

The `ricemath.dimensional` namespace is not published on Octave Packages or MATLAB File Exchange. It calls the Rust C library through one MEX gateway. There are no formulas in the MATLAB wrappers. All
numbers in the example and tests are test numbers, not material or fluid property data. The package archive contains a compiled MEX and is specific to its host platform and Octave ABI.

## Build with Octave

Use Octave 8 or later, `mkoctfile`, Cargo and Python 3 (for the package index). From the checkout root, build the static C library and the MEX as in the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-dimensional-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_dimensional_mex.mex
```

In Octave, from the same directory, set the paths and run the example:

```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'), fullfile(pwd(), 'matlab/pkg'));
run('matlab/examples/example.m');
archive = build_pkg(tempname(), which('ricemath_dimensional_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-dimensional');
```

`build_pkg(out_dir, mex_file)` returns the absolute path of `ricemath-dimensional-0.1.0.tar.gz`. Choose an output directory outside the checkout. The builder stages `matlab/src`, the generated
`+ricemath` namespace, the supplied MEX, DESCRIPTION, an INDEX from `tools/matlab/gen_mex.py --list`, and both licences under that directory. COPYING carries the MIT licence; LICENSE-MIT and
LICENSE-APACHE preserve both licence choices. The staging folder is removed on return. Installation requires no compilation or network access. Use `pkg unload ricemath-dimensional` and `pkg uninstall
-local ricemath-dimensional` to remove it. The package test uses a temporary prefix and package list and restores the session on cleanup.

## Build with MATLAB

A MATLAB installation with a configured C compiler is required. Build the static library with the Cargo command above. On a Linux host, from MATLAB at the checkout root:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_dimensional_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_dimensional_mex');
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
```

Use the linker flags and static library filename appropriate to other hosts. The gate does not run MATLAB: no MATLAB licence is available to it. Running MATLAB `checkcode` is an owner step (D54); the
Octave package manager is for Octave only.

## API

Every call below returns `out`; a fallible call also accepts `[out, err] = ...`. Named-number arguments use one coherent unit system. No unit conversion or property data is supplied. Ordinary numeric
inputs are converted to `double`. If any float input is `single`, all float inputs and the result use `single` and the C `_f32` export. The table lists both C forms with `[_f32]`. Compatible array
sizes broadcast by singleton expansion, including scalar inputs and empty arrays. `pi_value` and `prototype_value` take independent vectors rather than broadcasting them; any single model or prototype
vector selects single precision.

Exact inputs retain the C integer types: a dimension is a scalar struct with `exponents`, seven `int32` values in M, L, T, I, Theta, N, J order. `vars` is a row or column vector of these structs (1 to
16 variables, exponent magnitude at most 16). A rational has scalar `int64` fields `num` and `den`. Exact rational arithmetic reduces the result and makes its denominator positive. `powers` are an
`int64` vector; indices, capacities, `repeating`, `order` and `unknown` are `uint64`. Indices are zero based, as in C. `group` is a vector of rational structs. Text inputs are character vectors. Use
`Theta` as an ASCII spelling of the temperature symbol when needed.

Result descriptions in the table use these layouts:

- **dimension**: struct with `exponents` (1-by-7 `int32`).
- **rational**: struct with `num`, `den` (`int64`).
- **echelon**: struct with `entries` (7-by-1 cells, each 16-by-1 rational structs),
  `pivots` (7-by-1 `int32`), `rank` and `variables` (`int32`); only the first rank pivots are used.
- **basis**: `int64` column, 16 entries per C output row. Reshape with `reshape(out,16,[])`;
  only the first `numel(vars)` entries of each column are variable exponents.
- **groups**: rational struct column in the same 16-entry layout, including unused entries.
- **indices**: `uint64` column; **rank** and **predicate**: scalar `uint64` (predicate is 0 or 1).
- **number**: struct with `symbol`, `name`, `function`, `definition` (character rows),
  `denominator`, `factor_count` (`int32`), and `factors` (1-by-6 cells). Each factor has
  `dimension`, `exponent` (`int32`), `name`; only `factor_count` cells are used. Powers are
  `exponent / denominator`.
- **text**: character column from `format_dimension`; version is a character row.

Lengths and output counts are handled by the gateway. The optional `uint64` capacity for `format_dimension(d, capacity)` includes the null terminator; its default is the C text buffer size.

| C export | MATLAB call | Arguments in order | Result fields or type |
|---|---|---|---|
| `rm_dimensional_reynolds[_f32]` | `ricemath.dimensional.reynolds(rho, v, l, mu)` | `rho, v, l, mu` | double / single array |
| `rm_dimensional_reynolds_kinematic[_f32]` | `ricemath.dimensional.reynolds_kinematic(v, l, nu)` | `v, l, nu` | double / single array |
| `rm_dimensional_mach[_f32]` | `ricemath.dimensional.mach(v, c)` | `v, c` | double / single array |
| `rm_dimensional_froude[_f32]` | `ricemath.dimensional.froude(v, g, l)` | `v, g, l` | double / single array |
| `rm_dimensional_euler[_f32]` | `ricemath.dimensional.euler(dp, rho, v)` | `dp, rho, v` | double / single array |
| `rm_dimensional_strouhal[_f32]` | `ricemath.dimensional.strouhal(f, l, v)` | `f, l, v` | double / single array |
| `rm_dimensional_knudsen[_f32]` | `ricemath.dimensional.knudsen(lambda, l)` | `lambda, l` | double / single array |
| `rm_dimensional_weber[_f32]` | `ricemath.dimensional.weber(rho, v, l, sigma)` | `rho, v, l, sigma` | double / single array |
| `rm_dimensional_capillary[_f32]` | `ricemath.dimensional.capillary(mu, v, sigma)` | `mu, v, sigma` | double / single array |
| `rm_dimensional_bond[_f32]` | `ricemath.dimensional.bond(drho, g, l, sigma)` | `drho, g, l, sigma` | double / single array |
| `rm_dimensional_prandtl[_f32]` | `ricemath.dimensional.prandtl(cp, mu, k)` | `cp, mu, k` | double / single array |
| `rm_dimensional_nusselt[_f32]` | `ricemath.dimensional.nusselt(h, l, k)` | `h, l, k` | double / single array |
| `rm_dimensional_biot[_f32]` | `ricemath.dimensional.biot(h, l, k)` | `h, l, k` | double / single array |
| `rm_dimensional_peclet[_f32]` | `ricemath.dimensional.peclet(v, l, alpha)` | `v, l, alpha` | double / single array |
| `rm_dimensional_stanton[_f32]` | `ricemath.dimensional.stanton(h, rho, v, cp)` | `h, rho, v, cp` | double / single array |
| `rm_dimensional_fourier[_f32]` | `ricemath.dimensional.fourier(alpha, t, l)` | `alpha, t, l` | double / single array |
| `rm_dimensional_schmidt[_f32]` | `ricemath.dimensional.schmidt(nu, d)` | `nu, d` | double / single array |
| `rm_dimensional_sherwood[_f32]` | `ricemath.dimensional.sherwood(hm, l, d)` | `hm, l, d` | double / single array |
| `rm_dimensional_lewis[_f32]` | `ricemath.dimensional.lewis(alpha, d)` | `alpha, d` | double / single array |
| `rm_dimensional_mass_peclet[_f32]` | `ricemath.dimensional.mass_peclet(v, l, d)` | `v, l, d` | double / single array |
| `rm_dimensional_grashof[_f32]` | `ricemath.dimensional.grashof(g, beta, dt, l, nu)` | `g, beta, dt, l, nu` | double / single array |
| `rm_dimensional_rayleigh[_f32]` | `ricemath.dimensional.rayleigh(g, beta, dt, l, nu, alpha)` | `g, beta, dt, l, nu, alpha` | double / single array |
| `rm_dimensional_richardson[_f32]` | `ricemath.dimensional.richardson(g, beta, dt, l, v)` | `g, beta, dt, l, v` | double / single array |
| `rm_dimensional_eckert[_f32]` | `ricemath.dimensional.eckert(v, cp, dt)` | `v, cp, dt` | double / single array |
| `rm_dimensional_echelon_form` | `ricemath.dimensional.echelon_form(vars)` | `vars` | echelon |
| `rm_dimensional_rank` | `ricemath.dimensional.rank(vars)` | `vars` | rank |
| `rm_dimensional_product_dimension` | `ricemath.dimensional.product_dimension(vars, exponents)` | `vars, exponents` | dimension |
| `rm_dimensional_nullspace_basis` | `ricemath.dimensional.nullspace_basis(vars)` | `vars` | basis |
| `rm_dimensional_default_repeating` | `ricemath.dimensional.default_repeating(vars)` | `vars` | indices |
| `rm_dimensional_pi_groups` | `ricemath.dimensional.pi_groups(vars, repeating)` | `vars, repeating` | groups |
| `rm_dimensional_dimension_product` | `ricemath.dimensional.dimension_product(a, b)` | `a, b` | dimension |
| `rm_dimensional_dimension_quotient` | `ricemath.dimensional.dimension_quotient(a, b)` | `a, b` | dimension |
| `rm_dimensional_dimension_power` | `ricemath.dimensional.dimension_power(a, k)` | `a, k` | dimension |
| `rm_dimensional_rational_new` | `ricemath.dimensional.rational_new(num, den)` | `num, den` | rational |
| `rm_dimensional_rational_checked_add` | `ricemath.dimensional.rational_checked_add(a, b)` | `a, b` | rational |
| `rm_dimensional_rational_checked_sub` | `ricemath.dimensional.rational_checked_sub(a, b)` | `a, b` | rational |
| `rm_dimensional_rational_checked_mul` | `ricemath.dimensional.rational_checked_mul(a, b)` | `a, b` | rational |
| `rm_dimensional_rational_checked_div` | `ricemath.dimensional.rational_checked_div(a, b)` | `a, b` | rational |
| `rm_dimensional_rational_checked_neg` | `ricemath.dimensional.rational_checked_neg(a)` | `a` | rational |
| `rm_dimensional_format_dimension` | `ricemath.dimensional.format_dimension(d)` | `d` | text |
| `rm_dimensional_parse_dimension` | `ricemath.dimensional.parse_dimension(text)` | `text` | dimension |
| `rm_dimensional_find` | `ricemath.dimensional.find(symbol)` | `symbol` | number |
| `rm_dimensional_catalog` | `ricemath.dimensional.catalog(index)` | `index` | number |
| `rm_dimensional_archimedes[_f32]` | `ricemath.dimensional.archimedes(rho, drho, g, l, mu)` | `rho, drho, g, l, mu` | double / single array |
| `rm_dimensional_galilei[_f32]` | `ricemath.dimensional.galilei(g, l, nu)` | `g, l, nu` | double / single array |
| `rm_dimensional_morton[_f32]` | `ricemath.dimensional.morton(g, mu, drho, rho, sigma)` | `g, mu, drho, rho, sigma` | double / single array |
| `rm_dimensional_ohnesorge[_f32]` | `ricemath.dimensional.ohnesorge(mu, rho, sigma, l)` | `mu, rho, sigma, l` | double / single array |
| `rm_dimensional_dean[_f32]` | `ricemath.dimensional.dean(rho, v, d, mu, dc)` | `rho, v, d, mu, dc` | double / single array |
| `rm_dimensional_rossby[_f32]` | `ricemath.dimensional.rossby(v, f, l)` | `v, f, l` | double / single array |
| `rm_dimensional_ekman[_f32]` | `ricemath.dimensional.ekman(nu, f, l)` | `nu, f, l` | double / single array |
| `rm_dimensional_cauchy[_f32]` | `ricemath.dimensional.cauchy(rho, v, k_bulk)` | `rho, v, k_bulk` | double / single array |
| `rm_dimensional_stokes_number[_f32]` | `ricemath.dimensional.stokes_number(tau, v, l)` | `tau, v, l` | double / single array |
| `rm_dimensional_hartmann[_f32]` | `ricemath.dimensional.hartmann(b, l, sigma_e, mu)` | `b, l, sigma_e, mu` | double / single array |
| `rm_dimensional_jakob[_f32]` | `ricemath.dimensional.jakob(cp, dt, h_fg)` | `cp, dt, h_fg` | double / single array |
| `rm_dimensional_stefan[_f32]` | `ricemath.dimensional.stefan(cp, dt, l_f)` | `cp, dt, l_f` | double / single array |
| `rm_dimensional_graetz[_f32]` | `ricemath.dimensional.graetz(v, d, x, alpha)` | `v, d, x, alpha` | double / single array |
| `rm_dimensional_boiling[_f32]` | `ricemath.dimensional.boiling(q, mass_flux, h_fg)` | `q, mass_flux, h_fg` | double / single array |
| `rm_dimensional_damkohler[_f32]` | `ricemath.dimensional.damkohler(k, l, v)` | `k, l, v` | double / single array |
| `rm_dimensional_thiele_modulus[_f32]` | `ricemath.dimensional.thiele_modulus(l, k, d)` | `l, k, d` | double / single array |
| `rm_dimensional_mass_stanton[_f32]` | `ricemath.dimensional.mass_stanton(hm, v)` | `hm, v` | double / single array |
| `rm_dimensional_mass_biot[_f32]` | `ricemath.dimensional.mass_biot(hm, l, d)` | `hm, l, d` | double / single array |
| `rm_dimensional_repeating_by_preference` | `ricemath.dimensional.repeating_by_preference(vars, order)` | `vars, order` | indices |
| `rm_dimensional_is_repeating_set` | `ricemath.dimensional.is_repeating_set(vars, repeating)` | `vars, repeating` | predicate |
| `rm_dimensional_pi_value[_f32]` | `ricemath.dimensional.pi_value(group, values)` | `group, values` | double / single array |
| `rm_dimensional_prototype_value[_f32]` | `ricemath.dimensional.prototype_value(group, model, prototype, unknown)` | `group, model, prototype, unknown` | double / single array |
| `rm_dimensional_version` | `ricemath.dimensional.version()` | `` | version text |

The C helpers `rm_dimensional_error_kind`, `rm_dimensional_error_kind_name` and `rm_dimensional_catalog_len` have no separate namespace wrappers. Error information is returned in `err`, and catalog
entries are selected by zero-based index. The gateway's `functions` command lists all bound namespace functions. See [the C API](c-api.md) for the C structs and status encoding.

With one output, a core failure throws `ricemath:dimensional:<kind>`, for example `ricemath:dimensional:invalid_input` or `ricemath:dimensional:no_value`. With two outputs, success gives `err = []`; a
core failure gives `out = []` and an error struct: `status` (C status code), `kind_name`, `field`, `reason`, `message` (Rust Display text). Optional `expected`, `found`, `index` (`uint64`),
`expected_value`, `found_value` (`double`) exist only when the C detail sets them. Other C kinds are `null_pointer`, `panic`, `unknown_error`. Argument count, type, shape and broadcasting errors throw
`ricemath:dimensional:invalid_input` even in the two-output form. Array calls stop at the first core error and return no partial result.

## Bits

The wrappers contain no numerical formulas. The MEX calls the same f64 or f32 C exports as the other bindings. Integer and rational results preserve their exact types. Floating results are checked bit
for bit against native Rust results, including extreme inputs and error codes. Converting a value to `single` rounds its input before the call; it does not promise the same result as casting a double
result afterward. No comparison here assumes a fixed platform's printed float formatting.

## Lint and tests

Run `nice -n 10 tools/gate.sh`; success ends with `GATE GREEN`. It checks the generated bindings with `python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style matlab/`, `mh_lint matlab/` and
`mh_metric --ci matlab/` when installed, and lints the gateway C with the available C tools. The MATLAB style exception syntax is `% mh:ignore_style
-- <reason>`; a metric exception is `%| pragma Justify(mh_metric, "<metric>", "<reason>");`. This row needs no
exceptions.

With Octave and mkoctfile available, the gate builds the MEX and native fixture-results example, then calls `matlab/tests/run_tests.m`, which runs every `test_*.m` file's `%!test` blocks. Replay
checks all fixture rows, float bits, codes and detail fields. The documentation test compares the script and every output line below; a changed output names the mismatching line. The package test
builds, installs, loads and calls the package from a temporary prefix, then uninstalls it and removes the temporary folders with `onCleanup`. These new tests run in under one minute.

## Example

The complete script is [matlab/examples/example.m](../matlab/examples/example.m).

```matlab
% Checked MATLAB/Octave example. All numbers are test numbers, not property data.
% Copyright (c) 2026 Kevin J. Rice
fprintf('Re: %.12g\n', ricemath.dimensional.reynolds(2, 3, 4, 2));
fprintf('Pr single: %.12g\n', ricemath.dimensional.prandtl(single(2), 3, 4));
fprintf('Sc: %.12g\n', ricemath.dimensional.schmidt(6, 2));
fprintf('Gr: %.12g\n', ricemath.dimensional.grashof(2, 1, 3, 2, 2));
rational = ricemath.dimensional.rational_new(int64(6), int64(4));
fprintf('rational: %.12g/%.12g\n', rational.num, rational.den);
[value, err] = ricemath.dimensional.mach(1, 0);
fprintf('error: %.12g; %s; field %s; empty %.12g\n', ...
        err.status, err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
Re: 12
Pr single: 1.5
Sc: 3
Gr: 12
rational: 3/2
error: 513; invalid_input; field c; empty 1
```
