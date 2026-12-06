# Expansion plan after release 0.1 (SVERIF 3)

Scope: crate `ricemath-dimensional` (catalog shelf row MEAS-3). This document writes no code. It lists
candidates that a later row can start from. Sources are the ones in PROVENANCE.md only.

SKIPPED: download of upstream sources at the pinned versions (no network in this run). Upstream names below
come from the repository (PLAN.md, spec/, PROVENANCE.md) and from recall; each "upstream" entry must be
checked against the pinned documentation before its row starts. No reference value is written here: every
fixture comes from a generator in tools/oracle.

## Reading the table

- Kind: Convenience (C), Sibling (S), Adjacent (A).
- Oracle route: O (mpmath at 60 digits), X (independent library or plain float64), P (properties), as in spec/.
- Size: rows of size m. A Rust function with spec, oracle and fixtures is 1 to 2 rows. Each done-bar binding
  (C, wasm, Go, ctypes, pyo3) adds work: about 1 row for all bindings of one small function group.
- Licence: all upstreams of PROVENANCE.md are BSD-3-Clause, MIT or PSF. Textbook definitions are recalled
  (`read: none`) and are facts, not copied text. No data with its own source terms is needed by any candidate.

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Route | Size (rows) | Needs |
|---|---|---|---|---|---|---|---|
| 1 | C inverse | `solve_unknown<T>(group: &[Rational], target: T, values: &[T], unknown: usize) -> Result<T, Error>` | A user knows the target pi (for example a critical Re) and needs the one missing variable (frequent use; the inverse of `pi_value`) | none; mathematics of `pi_value` | O, X, P | 1 + 1 bindings | none |
| 2 | C input form | `rayleigh_from<T>(gr: T, pr: T) -> Result<T, Error>` | Users hold Gr and Pr, not the six raw inputs of `rayleigh` (textbook identity Ra = Gr Pr) | textbook, recalled; fluids 1.3.1 MIT for route X | O, X, P | 1 | none |
| 3 | C input form | `reynolds_flow<T>(q: T, d: T, nu: T) -> Result<T, Error>` (and a mass-flow form) | Pipe users measure volumetric or mass flow, not velocity (frequent use) | textbook, recalled; fluids 1.3.1 MIT (X) | O, X, P | 1 | owner decision on one or two forms |
| 4 | C batch | `pi_value_batch<T>(group: &[Rational], rows: &[&[T]], out: &mut [T]) -> Result<(), Error>` | Parameter sweeps call `pi_value` many times; one call saves binding overhead (frequent use) | none | O, P | 1 + bindings | owner decision on the C and wasm shape of slices of slices |
| 5 | C unit form | `reynolds_dynamic_from_kinematic` is already `reynolds_kinematic`; the open one is `knudsen` by diameter and pressure form | Gas users give pressure and temperature, not the mean free path (frequent use) | textbook, recalled | O, P | 1 | owner decision: gas constants are property data (rule: none in code), so reject unless the caller passes them |
| 6 | S named | `archimedes`, `galilei` (g, l, nu, rho ratio) | PLAN.md "more named numbers"; used in sedimentation and film flow | textbook, recalled; fluids.core (MIT) checked for route X | O, X, P | 1 (2 numbers in one row) | add to catalog and the catalog test |
| 7 | S named | `morton`, `dean` | PLAN.md "more named numbers"; bubble shape and curved-pipe flow | textbook, recalled; fluids.core (MIT) | O, X, P | 1 | check that `dean` needs a curvature radius input |
| 8 | S named | `damkohler`, `thiele` | PLAN.md "more named numbers"; reactor design | textbook, recalled; no upstream known | O, P | 1 | owner decision: Damköhler has several orders and definitions |
| 9 | S choice | `choose_repeating(order: &[usize], dims: &[Dimension]) -> Result<Vec<usize>, Error>` | PLAN.md "a choice of repeating variables by preference": users want Re in the form they know | the mathematics of `default_repeating` | O (exact), P | 1 | none; the reason of PLAN.md (0.1 uses one default choice) still holds as a scope reason only |
| 10 | S exponents | rational base-dimension exponents in `Dimension` | PLAN.md "rational exponents of base dimensions": needed for half powers, for example a diffusion length | none | exact | 2 plus every binding | breaking change of a public type: owner decision. The 0.1 reason (integer matrix route) holds for now |
| 11 | S scaling | `similarity` scaling of several unknowns at once (`prototype_values`) | A model test usually has more than one prototype value to predict (frequent use; extends `prototype_value`) | none | O, P | 1 | none |
| 12 | A homogeneity | `check_homogeneity(terms: &[&[Dimension]]) -> Result<(), Error>`; owner: this crate (MEAS-3) | Checking an equation has equal dimensions in every term is the first use of dimensional analysis (textbook) | textbook, recalled | exact, P | 1 | owner decision on the error type |
| 13 | A units | unit systems and conversion | PLAN.md: with `uom` (plan row MEAS-2) | uom (MIT OR Apache-2.0), not read | - | out of scope | owner: MEAS-2 owns it; this crate stays unit free |
| 14 | A correlations | Nusselt correlations (Dittus-Boelter, Gnielinski) | The next step after Re, Pr and Nu is Nu from Re and Pr (textbook) | fluids.conv_internal (MIT) at 1.3.1, to check; papers by name only | O, X | 3 or more | owner: a heat-transfer correlations crate, not this one |
| 15 | A pipe flow | friction factor (Colebrook and explicit forms) | The next topic after Re for pipe users (textbook) | fluids.friction (MIT) at 1.3.1, to check | O, X | 3 or more | owner: a pipe-flow crate. Fluid property data must stay out of this crate |

Row 5 is kept as a recorded rejection: it needs gas data, which the code may not hold.

## Draft specs

Draft specs are in docs/sverif/proposed/ (6 files, `status: proposed`): `solve_unknown`, `rayleigh_from`,
`reynolds_flow`, `archimedes_galilei`, `choose_repeating`, `check_homogeneity`. Each one is a candidate with
a small size and no new tool. They are not in spec/, which tools/check_specs.py checks.

## Ranked list (best ratio of use to size first)

1. `solve_unknown` (candidate 1): `proposed/solve_unknown.yaml`. Decide first: the error for a zero exponent
   of the unknown and for a target that gives a non-finite result.
2. `rayleigh_from` (candidate 2): `proposed/rayleigh_from.yaml`. Decide: the name of the family of
   "from a number" forms, so that later forms (for example Peclet from Re and Pr) follow one rule.
3. `reynolds_flow` (candidate 3): `proposed/reynolds_flow.yaml`. Decide: one volumetric form or also a
   mass-flow form, and the argument order.
4. `check_homogeneity` (candidate 12): `proposed/check_homogeneity.yaml`. Decide: the type of a term and
   the error that names the first bad term.
5. `choose_repeating` (candidate 9): `proposed/choose_repeating.yaml`. Decide: whether a preference list may
   be partial, and what a dependent choice returns.
6. `archimedes_galilei` (candidates 6 to 8, first group): `proposed/archimedes_galilei.yaml`. Decide:
   the definition (density ratio form) to adopt, since textbooks differ, and the catalog change.

Not drafted: candidates 4, 7, 8, 11 (next in order after the six), 5 (rejected), 10, 13 to 15 (owner or other
crate).
