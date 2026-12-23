# Optional uncertainty types

Status: implemented. Plain error types and plain formulas stay unchanged.

`Measured<T>` has private `value: T` and `std_dev: T` fields, with Debug,
Clone, Copy and PartialEq. `new(value, std_dev)` checks only the standard
deviation (finite and nonnegative); `exact(value)` stores zero deviation.
`value()` and `std_dev()` read the corresponding components. Both f32 and f64
are supported through the sealed Float trait. A temperature deviation is a
temperature difference.

`Uncertain<T>` is must_use, with public value, std_dev and optional Warning.
Display writes `value +/- std_dev`, followed by ` (warning: near_limit: input)`
when present. WarningKind is non_exhaustive and currently contains NearLimit.
Warning exposes kind and input. Unavailable exposes a static reason and writes
`unavailable: reason`. Field<T> is Result<Uncertain<T>, Unavailable>.
UncertainError is non_exhaustive with BadStdDev { input }, BadCorrelation
{ reason }, Unavailable(Unavailable) and Plain(Error); From<Error> preserves
plain errors. Its Display follows the owner-supplied type contract.
Propagated<T, N> exposes output and the full N-component gradient.

All 14 scalar forms are defined in the uncertainty sections of flow.yaml,
forces.yaml and convection.yaml. They share exact product differentiation and
the covariance quadratic form. Cholesky accepts positive semidefinite matrices,
including singular matrices, allowing 32 f64 epsilons for factorization roundoff.
Matrix entries and diagonals are checked exactly in the input float type.
The nominal value is calculated by the plain call in its original type.
Uncertainty arithmetic is in f64, with one final rounding of each returned f32
component. `_u` skips exact-input derivatives; `_propagate` checks the full
returned gradient. Nonfinite required slopes or deviations are unavailable.

Two sigma reaching a positive/nonnegative input boundary returns NearLimit.
Eckert's dt interval reaching the excluded zero pole is unavailable. Signed
zero crossings and scaled binary representation changes are smooth, so they
require no seam adjustment. There are no physical corners in this group.

Validation O: tests/uncertain.rs::reference_derivatives_and_variances replays
50-digit mpmath differentiation generated from the owning specs, at 1e-9
relative tolerance. Validation X: the unchanged flow, forces and convection
fixture tests replay independent plain values. Validation P: tests/uncertain.rs
checks bits, exactness, input ranges, zero slopes, covariance validity, singular
correlations, f32 widening and fixed-seed Monte Carlo for five functions.
No outside source was read; citation locator missing, read none.
