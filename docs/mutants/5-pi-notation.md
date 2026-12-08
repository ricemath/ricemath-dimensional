Not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

Each of the eight mutants gives the same result as the real code for every input
that the public API can pass. Line numbers are those of the row's head. Each
location also names the function and the operator, so you can find it if the
lines move. cargo-mutants edits the operator text in place, so the precedence
of the changed expression is that of the new text.

| Location | Mutation | Code fact that makes it equal |
|---|---|---|
| `src/notation.rs:91`, `format_dimension`, `exponent < 0` | `<` to `<=` | The `exponent == 0` branch above it runs `continue`, so this comparison never gets zero. |
| `src/notation.rs:194`, `parse_exponent`, `digits.is_empty() \|\| !all(..)` | `\|\|` to `&&` | The guard then never rejects, but `text.parse::<i32>()` rejects the same strings (empty, a lone or doubled sign, a non-ASCII digit, overflow), and `map_err` gives them the same `invalid_text()` error. |
| `src/pi.rs:454`, `evaluate`, `2 + 2 * 16 * 32` | first `+` to `*` | The capacity goes from 1026 to 2048, and only the filled slots (`..ni`, `..di`) go to `sqrt_ratio`. |
| `src/pi.rs:454`, `evaluate`, `2 + 2 * 16 * 32` | first `*` to `+` | The text becomes `2 + 2 + 16 * 32`, so the capacity goes from 1026 to 516, which is still more than the 512 slots on one side that `pi_value` can fill and the 482 that `prototype_value` can fill. |
| `src/pi.rs:461`, `evaluate`, `h * sign` | `*` to `/` | `prototype_value` allows only `power.abs() == 2`, so `sign = power / 2` is 1 or -1, and `h / sign == h * sign` for every `h` in [-32, 32]. |
| `src/pi.rs:465`, `evaluate`, first `c > 0` | `>` to `>=` | The comparison is in the body of `for _ in 0..c.abs()`, which does not run when `c == 0`, the only value where `>` and `>=` differ. |
| `src/pi.rs:469`, `evaluate`, second `c > 0` | `>` to `>=` | The comparison is in the body of `for _ in 0..c.abs()`, which does not run when `c == 0`, the only value where `>` and `>=` differ. |
| `src/rational.rs:92`, `Rational::reduce`, `d < 0` | `<` to `<=` | `reduce` returns an error for `den == 0` first, and `den / g` with `g = gcd(num, den) >= 1` dividing `den` is not zero, so `d` is never zero. |

How the slot limits are counted: `half_powers` lets a group have at most 16
entries (`MAX_VARIABLES`), and each doubled exponent has a magnitude of at most
32. `pi_value` puts `|h|` factors on one side for each entry, so at most
16 * 32 = 512 on one side. `prototype_value` puts `|h|` factors on each side for
each of the 15 other entries (480), plus 2 for the unknown, so at most 482.
`tests/mutants_5_pi_notation.rs` fills these limits: 512 slots in the numerator,
512 in the denominator, and the 482-slot prototype case with the unknown of
either sign.

## Timeout

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/rational.rs:24`, `gcd`, `a % b` | `%` to `/` | None. The loop `while b != 0` stops only when `b` reaches zero; with `a / b`, the input `a == b == 1` gives `r = 1` on every step, so the loop never ends. |

The test run times out (the mutant is caught by the timeout, not missed): every
`Rational::new(1, 1)`, also in `equal_numerator_and_denominator_reduce_to_one`,
enters this endless loop. The real code is correct; this row changes no code. The
location is given in the row's answer.
