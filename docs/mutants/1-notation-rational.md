Not caught before this row: 5; killed by this row: 2; listed as equivalent: 3.

The initial cargo-mutants 27.1.0 run tested 199 mutants: 186 caught, 3 missed, 9 unviable and 1 timeout; all three missed mutants are listed below.

| Location | Mutation | Reason |
|---|---|---|
| src/notation.rs:91 `format_dimension`, `exponent < 0` | `<` to `<=` | A zero exponent is skipped by `continue` before this test, so the comparison never sees 0. |
| src/notation.rs:194 `parse_exponent`, `digits.is_empty() \|\| !all(digit)` | `\|\|` to `&&` | `str::parse::<i32>` on the next line rejects an empty or non-digit string, so the result is the same error. |
| src/rational.rs:92 `Rational::reduce`, `d < 0` | `<` to `<=` | `d` is never 0: `den != 0` is checked first and the gcd divides it exactly. |

Killed: `src/nullspace.rs` `checked_lcm` (`||` to `&&`) by `lcm_with_zero_returns_before_the_gcd`, which uses `i64::MIN` with 0; `src/rational.rs` `checked_sub` (`*` to `+`) by `subtraction_with_unequal_denominators_is_exact` in `tests/mutants_1_notation_rational.rs`.

Timeout: `src/rational.rs:24` `gcd`, `%` to `/`. The loop has no iteration limit. With `a = b = 1` (reachable through `Rational::new(1, 1)`) the changed code gives `r = 1`, `a = 1`, `b = 1` again, so it never stops. The real code stops because `a % b` is below `b`. Location is written here for the owner; the code is not changed in this row.

The retained regression tests were rechecked: the four tests in `tests/mutants_1_notation_rational.rs` pass together in 0.01 seconds, and `nullspace::tests::lcm_with_zero_returns_before_the_gcd` passes in 0.00 seconds. Workspace tests, the validation-report comparison, and no-default-features tests also pass. No production code was changed during this verification.

A targeted cargo-mutants 27.1.0 rerun of the five listed missed mutations and the timeout mutation confirmed 2 caught, 3 missed (the equivalent mutations in the table), and 1 timeout. It used two workers to respect the repository CPU limit, a 60-second test timeout, and skipped the baseline after the broad rerun had passed it. The broad rerun was interrupted because its build times would exceed the session budget; its results are not a completed second 199-mutant audit.

The full gate subsequently exited 0 and ended with `GATE GREEN`, including the 228-check C smoke test, Go static analysis/race tests/cross builds, and Perl lint/format/tests. This verification used writable checkout-local temporary storage and analysis caches through `TMPDIR`, `XDG_CACHE_HOME`, and `GOLANGCI_LINT_CACHE`; it changed no gate checks or repository configuration. The earlier C disk-space, Go parallel-lint, and Perl argument-unpacking failures did not recur.
