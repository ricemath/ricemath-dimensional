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
		var got Dimension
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
			// Combine positive and negative powers separately only when each fits i32.
			if sum.Numer() < math.MinInt32 || sum.Numer() > math.MaxInt32 {
				t.Fatal(sum)
			}
			got.Exponents[axis] = int32(sum.Numer())
		}
		inverse, e := got.Power(-1)
		if e == nil {
			zero, e := got.Product(inverse)
			if e != nil || !zero.IsDimensionless() {
				t.Fatal(zero, e)
			}
		}
		count++
	}
	if count == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("product_dimension: %d exact O rows replayed through Rational; Dimension inverse property checked", count)
}
