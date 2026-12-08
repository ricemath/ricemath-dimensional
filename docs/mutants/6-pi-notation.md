Not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

# Mutation group 6: `src/pi.rs`, `src/notation.rs`, `src/rational.rs`

All eight mutants give the same result as the real code for every input that the
public API can pass, so no test can kill them. Line numbers are those of the row's
base. Each location also names the function and the operator, so you can find it
if the lines move. `tests/mutants_6_pi_notation.rs` tests the inputs next to each
changed operator (exponent 0, 1 and -1; refused exponent text; a negative
denominator; a zero exponent in a pi group), so a change that does alter the
result fails a test.

## Equivalent mutants

| Location | Mutation | Why it is equivalent |
|---|---|---|
| `src/notation.rs:91`, `format_dimension`, `exponent < 0` | `<` to `<=` | The loop runs `continue` for `exponent == 0` at the start of its body, so this comparison never sees 0, the only value where `<` and `<=` differ. |
| `src/notation.rs:194`, `parse_exponent`, `digits.is_empty() \|\| !all(..)` | `\|\|` to `&&` | The guard then refuses fewer strings, but `text.parse::<i32>()` refuses each of them (empty text, a lone or doubled sign, a non-digit), and `map_err` gives the same `invalid_text()` error. |
| `src/pi.rs:454`, `evaluate`, `2 + 2 * 16 * 32` | first `+` to `*` | The capacity goes from 1026 to 2048, and only the filled slots (`..ni`, `..di`) go to `sqrt_ratio`. |
| `src/pi.rs:454`, `evaluate`, `2 + 2 * 16 * 32` | first `*` to `+` | The text becomes `2 + 2 + 16 * 32` = 516, which is still more than the 512 slots on one side that `pi_value` can fill and the 482 that `prototype_value` can fill. |
| `src/pi.rs:461`, `evaluate`, `h * sign` | `*` to `/` | `prototype_value` accepts only `power.abs() == 2`, so `sign = power / 2` is 1 or -1, and `h / sign == h * sign` for each such `sign`. |
| `src/pi.rs:465`, `evaluate`, first `c > 0` | `>` to `>=` | The comparison is in the body of `for _ in 0..c.abs()`, which does not run when `c == 0`, the only value where `>` and `>=` differ. |
| `src/pi.rs:469`, `evaluate`, second `c > 0` | `>` to `>=` | The comparison is in the body of `for _ in 0..c.abs()`, which does not run when `c == 0`, the only value where `>` and `>=` differ. |
| `src/rational.rs:92`, `Rational::reduce`, `d < 0` | `<` to `<=` | `reduce` returns an error for `den == 0` first, and `den / g` with `g = gcd(num, den)` a divisor of a non-zero `den` is not zero, so `d` is never 0. |

How the slot limits are counted: `half_powers` lets a group have at most 16
entries (`MAX_VARIABLES`), and each doubled exponent has a magnitude of at most
32 (`MAX_EXPONENT` times 2). `pi_value` puts `|h|` factors on one side for each
entry, so at most 16 * 32 = 512. `prototype_value` puts `|h|` factors on each side
for each of the 15 other entries (480), plus 2 for the unknown, so at most 482.
`tests/mutants_5_pi_notation.rs` fills these limits.

## Timeout

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/rational.rs:24`, `gcd`, `a % b` | `%` to `/` | None. The loop `while b != 0` stops only when `b` becomes 0; with `a / b`, the input `a == b == 1` gives `r = 1` on each step, so the loop never ends. |

The test run times out, so the mutant is caught by the timeout, not missed: every
`Rational::new(1, 1)` enters this endless loop. The real code is correct (with `%`
the remainder is less than `b`, so `b` gets smaller on each step and the loop
ends). This row changes no code.
