package dimensional

import (
	"errors"
	"math"
	"testing"
)

func r(t *testing.T, n, d int64) Rational {
	t.Helper()
	v, err := NewRational(n, d)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func TestRationalReducedForm(t *testing.T) {
	for _, tc := range [][4]int64{{2, -4, -1, 2}, {0, -7, 0, 1}, {math.MinInt64, math.MinInt64, 1, 1}, {math.MinInt64, 2, math.MinInt64 / 2, 1}} {
		got := r(t, tc[0], tc[1])
		if got.Numer() != tc[2] || got.Denom() != tc[3] {
			t.Fatal(got)
		}
	}
	for _, tc := range [][2]int64{{1, 0}, {math.MinInt64, -1}, {1, math.MinInt64}} {
		_, err := NewRational(tc[0], tc[1])
		if err == nil {
			t.Fatal(tc)
		}
	}
	if !RationalFromInt(0).IsZero() || !RationalFromInt(1).IsInteger() {
		t.Fatal("flags")
	}
}

func TestRationalArithmetic(t *testing.T) {
	a, b := r(t, 1, 2), r(t, -2, 3)
	for _, tc := range []struct {
		op   func(Rational) (Rational, error)
		want Rational
	}{
		{a.CheckedAdd, r(t, -1, 6)}, {a.CheckedSub, r(t, 7, 6)}, {a.CheckedMul, r(t, -1, 3)}, {a.CheckedDiv, r(t, -3, 4)},
	} {
		got, err := tc.op(b)
		if err != nil || got != tc.want {
			t.Fatal(got, err)
		}
	}
	if got, err := a.CheckedNeg(); err != nil || got != r(t, -1, 2) {
		t.Fatal(got, err)
	}
	if _, err := a.CheckedDiv(RationalFromInt(0)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	for _, op := range []func() (Rational, error){RationalFromInt(math.MinInt64).CheckedNeg, func() (Rational, error) { return RationalFromInt(math.MaxInt64).CheckedAdd(RationalFromInt(1)) }, func() (Rational, error) { return RationalFromInt(math.MaxInt64).CheckedMul(RationalFromInt(2)) }} {
		if _, err := op(); !errors.Is(err, ErrNoValue) {
			t.Fatal(err)
		}
	}
}

func TestRationalFusedStep(t *testing.T) {
	for _, tc := range [][4]Rational{{RationalFromInt(1), r(t, 1<<40, 3), r(t, 3, 1<<40), RationalFromInt(0)}, {r(t, 5, 6), r(t, 1, 2), r(t, 1, 3), r(t, 2, 3)}} {
		got, err := tc[0].subMul(tc[1], tc[2])
		if err != nil || got != tc[3] {
			t.Fatal(got, err)
		}
	}
	if _, err := r(t, 1, math.MaxInt64).subMul(RationalFromInt(math.MaxInt64), RationalFromInt(math.MaxInt64)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

func TestRationalDisplay(t *testing.T) {
	if r(t, -3, 6).String() != "-1/2" || r(t, 8, 2).String() != "4" {
		t.Fatal("display")
	}
}
