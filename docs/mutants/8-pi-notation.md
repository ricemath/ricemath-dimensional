Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8 (pi.rs line 454 has two operator changes), plus 1 TIMEOUT mutant.

| Location | Mutation | Reason |
|---|---|---|
| src/notation.rs:91 format_dimension | `exponent < 0` to `<= 0` | The branch is inside `if exponent != 1`, and a zero exponent never reaches it because zero exponents are skipped before the symbol is written. |
| src/notation.rs:194 parse_exponent | `\|\|` to `&&` | An empty `digits` makes `all` true, so `&&` is false, but `text.parse()` then fails on the empty or sign-only text and returns the same error. |
| src/pi.rs:454 evaluate | `2 + 2*16*32` to `2 * 2*16*32` | CAPACITY only sizes the scratch arrays; the largest group needs 512 factors per side, so the larger array gives the same result. |
| src/pi.rs:454 evaluate | `2*16*32` to `2+16*32` | CAPACITY becomes 2+2+512 = 516, which still holds the 512 factors of the largest group, so the result is the same (tests `largest_group_uses_every_factor` and the negative one pin this). |
| src/pi.rs:461 evaluate | `h * sign` to `h / sign` | `sign` is only +1 or -1, so the product and the quotient are equal. |
| src/pi.rs:465 evaluate | `c > 0` to `c >= 0` | When `c` is 0 the loop `0..c.abs()` runs no step, so the test is never evaluated with 0. |
| src/pi.rs:469 evaluate | `c > 0` to `c >= 0` | Same fact: the inner test is only reached inside the loop, where `c` is not 0. |
| src/rational.rs:92 Rational::reduce | `d < 0` to `d <= 0` | `den` is not 0 (checked above) and `g` divides it, so `d` is never 0. |

## TIMEOUT

- src/rational.rs:24 gcd, `%` to `/`: the `while b != 0` loop has no iteration limit. With a = b = 1 the changed code sets r = 1, a = 1, b = 1 for ever. In the real code `a % b` shrinks `b` on each step, so the loop ends. The code is not changed in this row; the location is src/rational.rs:24 (loop at line 22).
