package dimensional

import (
	"math"
	"testing"
)

func basisBuffer(rows int, fill int64) [][]int64 {
	out := make([][]int64, rows)
	for i := range out {
		out[i] = make([]int64, 16)
		for j := range out[i] {
			out[i][j] = fill
		}
	}
	return out
}

func TestNullspaceBasisTailAndArithmetic(t *testing.T) {
	vars := []Dimension{NewDimension(1, -1, -2, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(1, -3, 0, 0, 0, 0, 0), NewDimension(1, -1, -1, 0, 0, 0, 0), NewDimension(0, 1, -1, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0)}
	out := basisBuffer(8, 7)
	failIf(t, must(Rank(vars)) != 3 || must(NullspaceBasis(vars, out)) != 4, "pipe flow")
	for _, row := range out[4:] {
		for _, v := range row {
			failIf(t, v != 7, row)
		}
	}
	for _, pair := range [][2]int64{{math.MinInt64, 2}, {math.MaxInt64, 3}} {
		_, err := checkedLCM(pair[0], pair[1])
		failIf(t, !errorMatches("NoValue", err), err)
	}
	_, err := checkedGCD(math.MinInt64, 1)
	failIf(t, !errorMatches("NoValue", err), err)
	for _, tc := range []struct{ a, b, gcd, lcm int64 }{{-6, 15, 3, 30}, {0, -4, 4, 0}, {0, 0, 0, 0}, {4, 6, 2, 12}, {-3, 5, 1, 15}, {0, 5, 5, 0}} {
		failIf(t, must(checkedGCD(tc.a, tc.b)) != tc.gcd || must(checkedLCM(tc.a, tc.b)) != tc.lcm, tc)
	}
}
