Not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

# Mutation group 8: `src/pi.rs`, `src/notation.rs`, `src/rational.rs`

The list of this group is the same as the list of group 6
([6-pi-notation.md](6-pi-notation.md)): eight mutants and one timeout, at the same
lines. Each of the eight was checked again against the code. None changes a result
that the public API can show. The tests next to each changed operator are in
`tests/mutants_6_pi_notation.rs`. `tests/mutants_8_pi_notation.rs` pins the largest
group (16 exponents of 16, positive and negative), where every factor slot of
`evaluate` is used.

## Equivalent mutants

| Location | Mutation | Why it is equivalent |
|---|---|---|
| `src/notation.rs:91`, `format_dimension`, `exponent < 0` | `<` to `<=` | The loop body starts with `continue` for `exponent == 0`, the only value where the two operators differ. |
| `src/notation.rs:194`, `parse_exponent`, `digits.is_empty() \|\| ..` | `\|\|` to `&&` | Each text that the guard refuses is also refused by `text.parse::<i32>()`, and `map_err` gives the same `invalid_text()` error. |
| `src/pi.rs:454`, `evaluate`, `CAPACITY` | first `+` to `*` | The capacity grows from 1026 to 2048, and only the filled slots (`..ni`, `..di`) go to `sqrt_ratio`. |
| `src/pi.rs:454`, `evaluate`, `CAPACITY` | first `*` to `+` | The capacity becomes 516, and the limits of `half_powers` (16 entries, doubled exponents up to 32) let one side fill at most 512 slots. |
| `src/pi.rs:461`, `evaluate`, `h * sign` | `*` to `/` | `prototype_value` accepts only `power.abs() == 2`, so `sign` is 1 or -1, and then `h / sign == h * sign`. |
| `src/pi.rs:465`, `evaluate`, first `c > 0` | `>` to `>=` | The loop `for _ in 0..c.abs()` does not run its body when `c == 0`. |
| `src/pi.rs:469`, `evaluate`, second `c > 0` | `>` to `>=` | The loop `for _ in 0..c.abs()` does not run its body when `c == 0`. |
| `src/rational.rs:92`, `Rational::reduce`, `d < 0` | `<` to `<=` | `reduce` refuses `den == 0` first, and a non-zero `den` divided by its divisor `g` is not 0. |

## Timeout

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/rational.rs:24`, `gcd`, `a % b` | `%` to `/` | None: `while b != 0` has no step count, and with `a == b == 1` each step gives `r = 1`, so the loop never ends. |

The real loop ends, because the remainder `a % b` is always less than `b`. The
code is not changed in this row. The location is `src/rational.rs:24`.
