package dimensional

import (
	"math/big"
	"strconv"
)

// Rational is a reduced, unitless num/den with den>0. Construct it with
// NewRational or RationalFromInt; its zero value is not a valid fraction.
type Rational struct{ num, den int64 }

// RationalFromInt constructs the unitless integer n/1; it cannot fail.
func RationalFromInt(n int64) Rational { return Rational{num: n, den: 1} }

// NewRational reduces unitless num/den. A zero den gives ErrInvalidInput
// (divisor); a reduced result outside int64 gives ErrNoValue.
func NewRational(num, den int64) (Rational, error) { return reduce(big.NewInt(num), big.NewInt(den)) }

// Numer returns the signed, unitless numerator; it cannot fail.
func (r Rational) Numer() int64 { return r.num }

// Denom returns the positive, unitless denominator; it cannot fail.
func (r Rational) Denom() int64 { return r.den }

// IsZero tests num=0 exactly, without units or errors.
func (r Rational) IsZero() bool { return r.num == 0 }

// IsInteger tests den=1 exactly, without units or errors.
func (r Rational) IsInteger() bool { return r.den == 1 }

// CheckedAdd computes unitless r+other; ErrNoValue means the reduced result exceeds int64.
func (r Rational) CheckedAdd(other Rational) (Rational, error) {
	a, b, c, d := r.wide(other)
	return reduce(a.Add(a.Mul(a, d), c.Mul(c, b)), b.Mul(b, d))
}

// CheckedSub computes unitless r-other; ErrNoValue means the reduced result exceeds int64.
func (r Rational) CheckedSub(other Rational) (Rational, error) {
	a, b, c, d := r.wide(other)
	return reduce(a.Sub(a.Mul(a, d), c.Mul(c, b)), b.Mul(b, d))
}

// CheckedMul computes unitless r*other; ErrNoValue means the reduced result exceeds int64.
func (r Rational) CheckedMul(other Rational) (Rational, error) {
	a, b, c, d := r.wide(other)
	return reduce(a.Mul(a, c), b.Mul(b, d))
}

// CheckedDiv computes unitless r/other; zero other gives ErrInvalidInput (divisor),
// and a reduced result outside int64 gives ErrNoValue.
func (r Rational) CheckedDiv(other Rational) (Rational, error) {
	a, b, c, d := r.wide(other)
	return reduce(a.Mul(a, d), b.Mul(b, c))
}

// CheckedNeg computes unitless -r; a MinInt64 numerator gives ErrNoValue.
func (r Rational) CheckedNeg() (Rational, error) {
	return reduce(new(big.Int).Neg(big.NewInt(r.num)), big.NewInt(r.den))
}

// String formats a unitless integer as p, otherwise p/q; it cannot fail.
func (r Rational) String() string {
	s := strconv.FormatInt(r.num, 10)
	if r.den == 1 {
		return s
	}
	return s + "/" + strconv.FormatInt(r.den, 10)
}

func (r Rational) wide(other Rational) (a, b, c, d *big.Int) {
	return big.NewInt(r.num), big.NewInt(r.den), big.NewInt(other.num), big.NewInt(other.den)
}

func reduce(num, den *big.Int) (Rational, error) {
	if den.Sign() == 0 {
		return Rational{}, &InvalidInputError{Name: "divisor", Reason: "must not be 0"}
	}
	g := new(big.Int).GCD(nil, nil, num, den)
	num.Quo(num, g)
	den.Quo(den, g)
	if den.Sign() < 0 {
		num.Neg(num)
		den.Neg(den)
	}
	if !num.IsInt64() || !den.IsInt64() {
		return Rational{}, tooLarge()
	}
	return Rational{num: num.Int64(), den: den.Int64()}, nil
}

// fits128 preserves the Rust fused step intermediate overflow checks.
func fits128(v *big.Int) bool {
	if v.Sign() >= 0 {
		return v.BitLen() <= 127
	}
	return new(big.Int).Not(v).BitLen() <= 127
}

func (r Rational) subMul(f, p Rational) (Rational, error) {
	den := new(big.Int).Mul(big.NewInt(f.den), big.NewInt(p.den))
	left := new(big.Int).Mul(big.NewInt(r.num), den)
	ce := new(big.Int).Mul(big.NewInt(f.num), big.NewInt(p.num))
	right := new(big.Int).Mul(ce, big.NewInt(r.den))
	num := new(big.Int).Sub(left, right)
	fullDen := new(big.Int).Mul(big.NewInt(r.den), den)
	for _, v := range []*big.Int{den, left, ce, right, num, fullDen} {
		if !fits128(v) {
			return Rational{}, tooLarge()
		}
	}
	return reduce(num, fullDen)
}
