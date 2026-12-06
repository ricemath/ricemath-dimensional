Previously not caught: 8; killed by this row: 0; equivalent: 8.

The original eight misses are equivalent for validated inputs, as detailed below.
Locations name functions and expressions because line numbers can move.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/notation.rs`, `format_dimension`, `exponent < 0` | `<` to `<=` | The earlier `exponent == 0` branch continues the loop, so this comparison never sees zero. |
| `src/notation.rs`, `parse_exponent`, syntax guard | `||` to `&&` | Empty digits make `all` vacuously true and nonempty digits make `is_empty` false, so the mutant always defers to `str::parse::<i32>`, which rejects the same malformed or out-of-range signed ASCII integers and maps every failure to the same error. |
| `src/pi.rs`, `evaluate`, `2 + 2 * 16 * 32` | first `+` to `*` | Increasing capacity from 1026 to 2048 cannot affect the used slices, since at most 512 factors per side are inserted by `pi_value` and 482 by `prototype_value`. |
| `src/pi.rs`, `evaluate`, `2 + 2 * 16 * 32` | first `*` to `+` | The resulting capacity 516 still exceeds the maximum 512 factors per side for `pi_value` and 482 for `prototype_value`, so no insertion is lost. |
| `src/pi.rs`, `evaluate`, `h * sign` | `*` to `/` | The validated unknown exponent makes `sign` exactly 1 or -1, and `h` lies in [-32, 32], where integer division by either sign equals multiplication without overflow. |
| `src/pi.rs`, `evaluate`, first `c > 0` | `>` to `>=` | When `c` is zero the enclosing `0..c.abs()` loop has no iterations, so its body cannot observe the changed comparison. |
| `src/pi.rs`, `evaluate`, second `c > 0` | `>` to `>=` | When `c` is zero the enclosing `0..c.abs()` loop has no iterations, so its body cannot observe the changed comparison. |
| `src/rational.rs`, `Rational::reduce`, `d < 0` | `<` to `<=` | Zero input denominators return before gcd, and dividing a nonzero denominator by its positive gcd cannot produce zero, so `d` is never zero. |

For the capacity bounds, a validated group has at most 16 entries, each with an
integer half-power of magnitude at most 32: `pi_value` inserts at most 16 * 32
factors into either array. In prototype evaluation each of the other 15 entries
inserts at most 32 into each array, and the unknown inserts two numerator factors,
so the numerator has at most 482 and the denominator at most 480. Only occupied
slices are passed to `sqrt_ratio`; unused capacity is unobservable through the API.

`tests/mutants_3_pi_notation.rs` checks exact powers of two with every factor slot
active, both signs of the unknown and known exponents, zero powers with extreme
finite values in both float types, notation zeros, signed integer grammar limits,
and reduction with zero numerators and extreme denominators. These tests support
the invariants above; equivalent mutations cannot make a behavioral test fail.
Expected numeric results follow exact integer arithmetic, rather than an oracle
copied from the implementation.

The supplied timeout is `src/rational.rs`, `gcd`, `a % b` changed to `a / b`.
There is **no iteration limit**: the loop stops only when `b == 0`. With inputs
`a = b = 1`, the mutant repeats `(1, 1)` forever, whereas Euclid's remainder
step terminates. `Rational::new(1, 1)` reaches that case, already exercised by the
new denominator boundary test. Production code is unchanged in this row.

Verification used cargo-mutants 27.1.0 with two workers to respect the repository
CPU limit. A second scan filtered to exactly the eight listed changes and the
one listed timeout completed all nine cases: eight MISSED and one TIMEOUT,
matching the analysis above (exit 3 is expected for this result). The broader
267-case scan completed 148 cases before it was interrupted to leave time for the project gate within the
session limit; it did not complete, so this report does not claim an exhaustive
mutation scan. All MISSED cases observed in either run appear in the table.

The full Rust test suite and focused Clippy checks pass. The six new tests take
less than one second together, including in the no_std host test run.

The project gate passed all steps before the XLL Wine harness, including normal
and no_std Rust tests, fixture integrity, linting, C, WebAssembly, Go, Perl,
Python, MATLAB, Excel, and XLL compilation/static analysis. It could not finish:
Wine reports `wineserver: mkdir /run/user/1000/wine/server-fc02-13651195:
Read-only file system`. Retrying with a different inherited `XDG_RUNTIME_DIR`
and with that variable unset did not resolve the sandbox runtime failure.
`GATE GREEN` was not reached; no gate or production source was changed to bypass it.
