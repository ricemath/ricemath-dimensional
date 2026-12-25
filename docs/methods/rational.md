# Methods of the rational module (src/rational.rs). Written from the code.

A `Rational` holds an `i64` numerator `num` and an `i64` denominator `den`. It is always reduced: `den > 0` and gcd(`num`, `den`) = 1. Zero is 0/1. Each operation widens its operands to `i128`, forms the exact result as a fraction, and reduces it with one private step, `reduce`:

1. If the denominator is 0, return `Error::InvalidInput` naming `divisor`.
2. Divide the numerator and the denominator by their greatest common divisor (Euclid's algorithm on the absolute values).
3. If the denominator is negative, change the sign of both.
4. Convert both to `i64`; if one does not fit, return `Error::NoValue`.

Every result is exact. The operations use the rules of fractions of school arithmetic; each equation below is the definition of the operation on the rational numbers, so no further source is needed. The products of two `i64` values fit in `i128`, so the intermediate sums cannot overflow.

## Rational::from_int

What it calculates: the whole number `n` as the fraction n/1. Step: store `num = n`, `den = 1`. A whole number over 1 is already reduced. It cannot fail; every `i64` is valid.

## Rational::new

What it calculates: the reduced fraction `num/den`. Equation: the value is `num / den`, and `reduce` gives the unique pair with `den > 0` and gcd 1 that has the same value. Steps: widen both to `i128`, call `reduce`. Errors: `den = 0` gives `Error::InvalidInput` (`divisor`); a reduced part that does not fit in `i64` gives `Error::NoValue` (for example `i64::MIN` over -1).

## Rational::numer

The numerator of the reduced fraction; its sign is the sign of the value. It returns the stored field `num`. It cannot fail.

## Rational::denom

The denominator of the reduced fraction; always greater than 0. It returns the stored field `den`. It cannot fail.

## Rational::is_zero

True when the value is 0. Step: `num == 0`. Because the fraction is reduced, 0 is stored only as 0/1, so this test is exact. It cannot fail.

## Rational::is_integer

True when the value is a whole number. Step: `den == 1`. Because the fraction is reduced, a whole number has denominator 1 and no other value does. It cannot fail.

## Rational::checked_add

Equation: a/b + c/d = (a d + c b) / (b d). Derivation: bring both fractions to the common denominator b d by multiplying the numerator and the denominator of the first by d and of the second by b; add the numerators. Steps: widen to `i128`, form `a*d + c*b` and `b*d`, call `reduce`. Errors: `Error::NoValue` when the reduced result does not fit in `i64`.

## Rational::checked_sub

Equation: a/b - c/d = (a d - c b) / (b d). Derivation as for addition, with the numerators subtracted. Steps: widen to `i128`, form `a*d - c*b` and `b*d`, call `reduce`. Errors: `Error::NoValue` when the reduced result does not fit in `i64`.

## Rational::checked_mul

Equation: (a/b) (c/d) = (a c) / (b d). Derivation: the definition of the product of two fractions. Steps: widen to `i128`, form `a*c` and `b*d`, call `reduce`. Errors: `Error::NoValue` when the reduced result does not fit in `i64`.

## Rational::checked_div

Equation: (a/b) / (c/d) = (a d) / (b c), for c not 0. Derivation: division by a fraction is multiplication by its inverse d/c. Steps: widen to `i128`, form `a*d` and `b*c`, call `reduce`. Errors: a zero divisor makes `b*c = 0`, so `reduce` gives `Error::InvalidInput` (`divisor`); `Error::NoValue` when the reduced result does not fit in `i64`.

## Rational::checked_neg

Equation: -(a/b) = (-a)/b. Steps: negate the numerator in `i128`, keep the denominator, call `reduce`. Errors: `Error::NoValue` only when the result does not fit in `i64` (the numerator `i64::MIN` is the only case that can).
