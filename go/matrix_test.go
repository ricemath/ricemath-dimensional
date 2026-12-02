package dimensional

import (
	"slices"
	"testing"
)

func TestEchelonRankAndProductDimension(t *testing.T) {
	vars := []Dimension{NewDimension(0, 0, 1, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(1, 0, 0, 0, 0, 0, 0), NewDimension(0, 1, -2, 0, 0, 0, 0)}
	e := must(NewEchelon(vars))
	failIf(t, e.Rank() != 3 || e.Variables() != 4 || !slices.Equal(e.Pivots(), []int{0, 1, 2}), e)
	for row, want := range []int64{-2, 1, 0} {
		failIf(t, e.Entry(row, 3) != RationalFromInt(want), row)
	}
	failIf(t, e.Entry(9, 0) != RationalFromInt(0), "outside storage")
	failIf(t, must(ProductDimension(vars[:2], []int64{-1, 1})) != NewDimension(0, 1, -1, 0, 0, 0, 0), "speed")
}
