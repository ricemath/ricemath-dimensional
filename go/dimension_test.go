package dimensional

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dimensional-rust/go/internal/fixture"
)

func TestDimensionDerivedDimensions(t *testing.T) {
	density := NewDimension(1, -3, 0, 0, 0, 0, 0)
	speed := NewDimension(0, 1, -1, 0, 0, 0, 0)
	length := NewDimension(0, 1, 0, 0, 0, 0, 0)
	re, err := density.Product(speed)
	if err != nil {
		t.Fatal(err)
	}
	re, err = re.Product(length)
	if err != nil {
		t.Fatal(err)
	}
	re, err = re.Quotient(NewDimension(1, -1, -1, 0, 0, 0, 0))
	if err != nil || !re.IsDimensionless() || length.IsDimensionless() {
		t.Fatal(re, err)
	}
	for _, tc := range []struct{ a, b, want Dimension }{
		{NewDimension(1, 1, -2, 0, 0, 0, 0), NewDimension(0, 2, 0, 0, 0, 0, 0), NewDimension(1, -1, -2, 0, 0, 0, 0)},
		{NewDimension(1, 2, -2, 0, 0, 0, 0), NewDimension(0, 0, 1, 0, 0, 0, 0), NewDimension(1, 2, -3, 0, 0, 0, 0)},
	} {
		if got, err := tc.a.Quotient(tc.b); err != nil || got != tc.want {
			t.Fatal(got, err)
		}
	}
	if got, err := length.Power(3); err != nil || got != NewDimension(0, 3, 0, 0, 0, 0, 0) {
		t.Fatal(got, err)
	}
}

func TestDimensionCheckedExponents(t *testing.T) {
	for axis := range 7 {
		var big, one Dimension
		big.Exponents[axis], one.Exponents[axis] = math.MaxInt32, 1
		if _, err := big.Product(one); !errors.Is(err, ErrNoValue) {
			t.Fatal(err)
		}
		big.Exponents[axis] = math.MinInt32
		if _, err := big.Quotient(one); !errors.Is(err, ErrNoValue) {
			t.Fatal(err)
		}
		if _, err := one.Power(math.MinInt32); err != nil {
			t.Fatal(err)
		}
		big.Exponents[axis] = 2
		if _, err := big.Power(math.MaxInt32); !errors.Is(err, ErrNoValue) {
			t.Fatal(err)
		}
	}
	if NewDimension(1, 2, 3, 4, 5, 6, 7).Exponents != [7]int32{1, 2, 3, 4, 5, 6, 7} || !(Dimension{}).IsDimensionless() {
		t.Fatal("exponents")
	}
}

func fixtureInts(t *testing.T, text string) []int64 {
	t.Helper()
	parts := strings.Split(text, ",")
	out := make([]int64, len(parts))
	for i, p := range parts {
		v, err := strconv.ParseInt(p, 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		out[i] = v
	}
	return out
}

func TestDimensionRationalReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, row := range table.Rows {
		if row[0] != "product_dimension" || row[2] != "-" {
			continue
		}
		args, want := fixtureInts(t, row[1]), fixtureInts(t, row[3])
		n := int(args[0])
		for axis := range 7 {
			sum := RationalFromInt(0)
			for j := range n {
				term, e := RationalFromInt(args[1+7*j+axis]).CheckedMul(RationalFromInt(args[1+7*n+j]))
				if e != nil {
					t.Fatal(e)
				}
				sum, e = sum.CheckedAdd(term)
				if e != nil {
					t.Fatal(e)
				}
			}
			if sum.Numer() != want[axis] || !sum.IsInteger() {
				t.Fatal(row, sum)
			}
		}
		count++
	}
	if count == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("product_dimension: %d exact O rows replayed through Rational", count)
}

func TestDimensionFloatHelpers(t *testing.T) {
	type named32 float32
	if !is32[named32]() || is32[float64]() || epsilon[float32]() != 1.0/(1<<23) || epsilon[float64]() != 1.0/(1<<52) {
		t.Fatal("precision")
	}
	if sqrt(float32(2.25)) != 1.5 || sqrt(4.0) != 2 || abs(float32(-2.5)) != 2.5 || math.Signbit(abs(math.Copysign(0, -1))) {
		t.Fatal("math")
	}
	m, e := frexp(float32(-0.375))
	if m != -0.75 || e != -1 || ldexp(m, e) != -0.375 {
		t.Fatal(m, e)
	}
	if ldexp(float32(0.5), -148) != math.SmallestNonzeroFloat32 || isFinite(ldexp(float32(0.5), 129)) {
		t.Fatal("range")
	}
	for _, tc := range []struct {
		v   float64
		r   rule
		bad bool
	}{{2.5, positive, false}, {0, positive, true}, {0, nonNegative, false}, {-1, nonNegative, true}, {-3, finiteRule, false}, {math.NaN(), finiteRule, true}, {math.Inf(-1), positive, true}} {
		_, err := check("v", tc.v, tc.r)
		if errors.Is(err, ErrInvalidInput) != tc.bad {
			t.Fatal(tc, err)
		}
	}
	if v, err := finite(0.5); err != nil || v != 0.5 {
		t.Fatal(v, err)
	}
	if _, err := finite(math.Inf(1)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
