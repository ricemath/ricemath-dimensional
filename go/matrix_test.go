package dimensional

import (
	"errors"
	"math"
	"slices"
	"strconv"
	"testing"
)

func convectionDimensions() []Dimension {
	return []Dimension{NewDimension(1, 0, -3, 0, -1, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(1, 1, -3, 0, -1, 0, 0), NewDimension(0, 1, -1, 0, 0, 0, 0), NewDimension(1, -3, 0, 0, 0, 0, 0), NewDimension(1, -1, -1, 0, 0, 0, 0), NewDimension(0, 2, -2, 0, -1, 0, 0)}
}

func TestRankReplays(t *testing.T) {
	r := replay[float64](t, "rank", func(_ []float64, s string) (any, error) {
		vars, _ := variables(s)
		n, err := Rank(vars)
		return strconv.Itoa(n), err
	})
	failIf(t, r.rows != 26 || r.errorRows != 4 || r.xRows != 22, r)
	t.Logf("rank: %+v", r)
}

func TestProductDimensionReplays(t *testing.T) {
	r := replay[float64](t, "product_dimension", func(_ []float64, s string) (any, error) {
		vars, exponents := variables(s)
		d, err := ProductDimension(vars, exponents)
		return join(d.Exponents[:]), err
	})
	failIf(t, r.rows != 89 || r.errorRows != 26 || r.xRows != 42, r)
	t.Logf("product_dimension: %+v", r)
}

func TestRankPropertiesAndNamedGroups(t *testing.T) {
	vars := convectionDimensions()
	e := must(NewEchelon(vars))
	failIf(t, e.Rank() != 4 || e.Variables() != 7 || !slices.Equal(e.Pivots(), []int{0, 1, 3, 4}), e)
	turned := append(slices.Clone(vars[3:]), vars[:3]...)
	for range 2 {
		failIf(t, must(Rank(turned)) != 4, turned)
		slices.Reverse(turned)
	}
	for _, powers := range [][]int64{{1, 1, -1, 0, 0, 0, 0}, {0, 1, 0, 1, 1, -1, 0}, {0, 0, -1, 0, 0, 1, 1}} {
		failIf(t, !must(ProductDimension(vars, powers)).IsDimensionless(), powers)
	}
	failIf(t, must(ProductDimension(vars, []int64{1, 0, 0, 0, 0, 0, 0})) != vars[0], "identity")
}

func TestEchelonPendulum(t *testing.T) {
	e := must(NewEchelon([]Dimension{NewDimension(0, 0, 1, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(1, 0, 0, 0, 0, 0, 0), NewDimension(0, 1, -2, 0, 0, 0, 0)}))
	failIf(t, e.Rank() != 3 || e.Variables() != 4 || !slices.Equal(e.Pivots(), []int{0, 1, 2}), e)
	for row, want := range []int64{-2, 1, 0} {
		failIf(t, e.Entry(row, 3) != RationalFromInt(want), row)
	}
	for _, at := range [][2]int{{9, 0}, {-1, 0}, {0, -1}, {0, 16}, {0, 4}} {
		failIf(t, e.Entry(at[0], at[1]) != RationalFromInt(0), at)
	}
	e = must(NewEchelon([]Dimension{NewDimension(0, 2, 0, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0)}))
	failIf(t, e.Entry(0, 1) != must(NewRational(1, 2)), e)
}

func TestRankInputRuleAndProductDimensionChecks(t *testing.T) {
	for _, vars := range [][]Dimension{nil, make([]Dimension, 17), {NewDimension(0, 17, 0, 0, 0, 0, 0)}, {NewDimension(math.MinInt32, 0, 0, 0, 0, 0, 0)}} {
		_, err := Rank(vars)
		var invalid *InvalidInputError
		failIf(t, !errors.As(err, &invalid) || invalid.Name != "vars", err)
		_, err = ProductDimension(vars, nil)
		failIf(t, !errorMatches("InvalidInput:vars", err), err)
	}
	for _, tc := range []struct { vars []Dimension; rank int }{{make([]Dimension, 3), 0}, {make([]Dimension, 16), 0}, {[]Dimension{NewDimension(16, -16, 0, 0, 0, 0, 0)}, 1}} {
		failIf(t, must(Rank(tc.vars)) != tc.rank, tc)
	}
	vars := []Dimension{NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(0, 0, 1, 0, 0, 0, 0)}
	failIf(t, must(ProductDimension(vars, []int64{1, -1})) != NewDimension(0, 1, -1, 0, 0, 0, 0), "speed")
	_, err := ProductDimension(vars, []int64{1})
	failIf(t, !errorMatches("InvalidInput:exponents", err), err)
	_, err = ProductDimension(vars, []int64{1 << 40, 0})
	failIf(t, !errors.Is(err, ErrNoValue), err)
	vars[1] = vars[0]
	failIf(t, !must(ProductDimension(vars, []int64{math.MinInt64, math.MaxInt64})).ExponentsEqualForTest(-1), "wide cancellation")
}

func (d Dimension) ExponentsEqualForTest(length int32) bool { return d == NewDimension(0, length, 0, 0, 0, 0, 0) }
