Previously uncaught: 10; killed by this row: 2; equivalent: 8.

The regression tests are in `tests/mutants_2_pi_notation.rs` and run for both
`f32` and `f64` without fixtures or approximate comparisons.

| Location | Mutation killed | Observable regression |
|---|---|---|
| `src/pi.rs:436`, `half_powers` | `*` to `+` | `exponents_outside_bounds_report_group_before_values` rejects integral exponents +/-17 as `group` errors before invalid values; the mutant admits them. |
| `src/pi.rs:436`, `half_powers` | `*` to `/` | `allowed_exponent_boundaries_have_exact_values` accepts +/-31/2 and checks exact power-of-two bits through both public entry points; the mutant rejects these valid exponents. |

Equivalent mutants:

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/notation.rs:91`, `format_dimension` | `<` to `<=` | Zero exponents have already executed `continue`, so the comparison cannot receive zero. |
| `src/notation.rs:194`, `parse_exponent` | `||` to `&&` | The subsequent `i32` parser accepts exactly the same optional-sign ASCII decimal grammar and maps every rejected string to the same `invalid_text()` error. |
| `src/pi.rs:454`, `evaluate` | first `+` to `*` | Capacity rises from 1026 to 2048, while at most 512 factors per buffer are needed by `pi_value` and 482 by `prototype_value`, and unused entries are excluded from `sqrt_ratio`. |
| `src/pi.rs:454`, `evaluate` | first `*` to `+` | Capacity falls from 1026 to 516, still exceeding the 512-factor bound for `pi_value` and 482-factor bound for `prototype_value`, and unused entries are excluded from `sqrt_ratio`. |
| `src/pi.rs:461`, `evaluate` | `*` to `/` | The public prototype caller validates the unknown exponent as +/-1, so `sign` is exactly +1 or -1 and multiplication equals division for every bounded `h`. |
| `src/pi.rs:465`, `evaluate` | `>` to `>=` | The comparison is inside `0..c.abs()`, whose body never executes for the only differing input `c == 0`. |
| `src/pi.rs:469`, `evaluate` | `>` to `>=` | The comparison is inside `0..c.abs()`, whose body never executes for the only differing input `c == 0`. |
| `src/rational.rs:92`, `Rational::reduce` | `<` to `<=` | The denominator is checked nonzero before division by its positive common divisor, so the reduced denominator `d` cannot be zero. |

The factor bounds follow from at most 16 group entries with doubled exponent
magnitude at most 32: direct evaluation uses at most 16 * 32 factors per buffer;
prototype evaluation uses at most 15 * 32 plus the two factors for the unknown.
The private evaluator is reached only through the two validating public callers.

Timeout analysis:

| Location | Mutation | Iteration limit and consequence |
|---|---|---|
| `src/rational.rs:24`, `gcd` | `%` to `/` | There is no iteration limit: `while b != 0` relies on the Euclidean remainder decreasing, and division can leave `(a, b) == (1, 1)` unchanged forever, including when `Rational::new(1, 1)` calls it. |

Production code is unchanged; the timeout mutation exposes an unbounded mutated
loop, not a failure of the original Euclidean algorithm.

Validation used cargo-mutants 27.1.0 with two workers and two jobserver tasks,
a 10-second test timeout, and `--lib --test mutants_2_pi_notation --test notation
--test repeating`. The new executable reuses the existing pi, rational regression,
and similarity test modules; notation and repeating remain separate to load their
shared helper only once per executable. The supplied eleven-site run completed:
8 missed (the eight equivalents above), 2 caught, and 1 timeout. Both bound
mutations were caught with the production source left unchanged.

The unfiltered command and broader follow-up sweeps were started; a completed
267-mutant result is not claimed here. The completed result above covers precisely
the ten supplied survivors and the supplied timeout. Broader sweep output remains
under `target/` and is not part of this change.

The complete project gate exited 0 and ended with `GATE GREEN`. It used writable
caches under `target/gate-cache` through `XDG_CACHE_HOME`, `GOCACHE`, and
`GOLANGCI_LINT_CACHE`, with `GOMAXPROCS=2`; the initial gate attempt stopped at
staticcheck's read-only default cache. The gate passed the new tests in both
standard and no_std configurations. No production source was changed.
