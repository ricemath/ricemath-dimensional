Not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

Each of the eight mutants gives the same result as the real code for every input
that the public API can pass. Line numbers are those of the row's head. Each
location also names the function and the operator, so you can find it if the
lines move.

| Location | Mutation | Code fact that makes it equal |
|---|---|---|
| `src/notation.rs:91`, `format_dimension`, `exponent < 0` | `<` to `<=` | The `exponent == 0` branch above it runs `continue`, so this comparison never gets zero. |
| `src/notation.rs:194`, `parse_exponent`, `digits.is_empty() \|\| !all(..)` | `\|\|` to `&&` | The guard then never rejects, but `text.parse::<i32>()` rejects the same strings (empty, a lone or doubled sign, a non-ASCII digit, overflow), and `map_err` gives them the same `invalid_text()` error. |
| `src/pi.rs:454`, `evaluate`, `2 + 2 * 16 * 32` | first `+` to `*` | The capacity goes from 1026 to 2048. The callers fill at most 512 slots on one side, and only the filled slots (`..ni`, `..di`) go to `sqrt_ratio`. |
| `src/pi.rs:454`, `evaluate`, `2 + 2 * 16 * 32` | first `*` to `+` | The capacity goes from 1026 to 516. That is still more than the 512 slots on one side that `pi_value` can fill, and the 482 that `prototype_value` can fill. |
| `src/pi.rs:461`, `evaluate`, `h * sign` | `*` to `/` | `prototype_value` allows only `power.abs() == 2`, so `sign = power / 2` is 1 or -1, and `h / sign == h * sign` for every `h` in [-32, 32]. |
| `src/pi.rs:465`, `evaluate`, first `c > 0` | `>` to `>=` | The comparison is in the body of `for _ in 0..c.abs()`, and that body does not run when `c == 0`, which is the only value where `>` and `>=` differ. |
| `src/pi.rs:469`, `evaluate`, second `c > 0` | `>` to `>=` | The comparison is in the body of `for _ in 0..c.abs()`, and that body does not run when `c == 0`, which is the only value where `>` and `>=` differ. |
| `src/rational.rs:92`, `Rational::reduce`, `d < 0` | `<` to `<=` | `reduce` returns an error for `den == 0` first, and `den / g` with `g = gcd(num, den) >= 1` dividing `den` is not zero, so `d` is never zero. |

How the slot limits are counted: `half_powers` lets a group have at most 16
entries (`MAX_VARIABLES`), and each doubled exponent has a magnitude of at most
32. `pi_value` puts `|h|` factors on one side for each entry, so at most
16 * 32 = 512 on one side. `prototype_value` puts `|h|` factors on each side for
each of the 15 other entries (480), plus 2 for the unknown, so at most 482.
`evaluate` is private, and only these two callers use it. Both callers check the
group first.

`tests/mutants_4_pi_notation.rs` adds boundary tests that support these facts:
half-integer exponents (odd `h`), an unknown of either sign with half-integer
known exponents, exponents of `+1` and `-1` in notation, and negative
denominators going through `reduce` from `Rational::new` and from `checked_div`.
Expected values are exact powers of two found by exact arithmetic. The
maximum-group and zero-exponent cases are already in
`tests/mutants_3_pi_notation.rs`. A test cannot kill an equivalent mutant, so
this row kills no mutant.

## Timeout

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/rational.rs:24`, `gcd`, `a % b` | `%` to `/` | **None.** The `while b != 0` loop has no iteration limit and stops only when `b` becomes 0. With `a = b = 1` the mutant computes `1 / 1 = 1` every time, so `(a, b)` stays `(1, 1)` forever. The real remainder step makes `b` smaller on each turn, so the real loop always stops. |

The real code is correct: the loop stops because the remainder `a % b < b`, which
makes `b` smaller on each turn. No change to `src/` is made in this row.

## Verification

I ran cargo-mutants 27.1.0 at the row's head, with the command of the task and
`--re 'evaluate|format_dimension|parse_exponent|Rational::reduce|gcd'`,
`-j 2` (the machine has 2 CPUs) and `--timeout 60`. Result: 61 mutants, 49
caught, 3 unviable, 8 missed and 1 timeout. The 8 missed mutants are the 8 rows
of the first table, and the timeout is the row of the second table. I did not run
the unfiltered scan of all three files (about 267 mutants, more than 30 minutes
on this machine) in this row.
