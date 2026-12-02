package dimensional

import (
	"errors"
	"math"
	"slices"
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

func TestNullspaceBasisReplays(t *testing.T) {
	r := replay[float64](t, "nullspace_basis", func(_ []float64, s string) (any, error) {
		vars, rest := variables(s)
		out := basisBuffer(int(rest[0]), 0)
		k, err := NullspaceBasis(vars, out)
		text := make([]int64, 1, 1+len(vars)*k)
		text[0] = int64(k)
		for _, row := range out[:k] {
			text = append(text, row[:len(vars)]...)
		}
		return join(text), err
	})
	failIf(t, r.rows != 64 || r.errorRows != 24 || r.xRows != 40, r)
	t.Logf("nullspace_basis: %+v", r)
}

func TestNullspaceBasisGroupsAreDimensionlessAndPrimitive(t *testing.T) {
	for _, row := range exactRows() {
		if row[0] != "nullspace_basis" || row[2] != "-" {
			continue
		}
		vars, rest := variables(row[1])
		out := basisBuffer(int(rest[0])+1, 7)
		k := must(NullspaceBasis(vars, out))
		e := must(NewEchelon(vars))
		failIf(t, k != len(vars)-e.Rank(), k)
		group := 0
		for column := range vars {
			if slices.Contains(e.Pivots(), column) {
				continue
			}
			vector := out[group][:len(vars)]
			failIf(t, !must(ProductDimension(vars, vector)).IsDimensionless() || vector[column] <= 0, vector)
			gcd := int64(0)
			for j, v := range vector {
				gcd = must(checkedGCD(gcd, v))
				failIf(t, j != column && !slices.Contains(e.Pivots(), j) && v != 0, vector)
			}
			failIf(t, gcd != 1, vector)
			for _, v := range out[group][len(vars):] {
				failIf(t, v != 0, out[group])
			}
			group++
		}
		for _, tail := range out[k:] {
			for _, v := range tail {
				failIf(t, v != 7, tail)
			}
		}
	}
}

func TestNullspaceBasisPipeFlowAndOutputChecks(t *testing.T) {
	vars := []Dimension{NewDimension(1, -1, -2, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(1, -3, 0, 0, 0, 0, 0), NewDimension(1, -1, -1, 0, 0, 0, 0), NewDimension(0, 1, -1, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0)}
	out := basisBuffer(8, 7)
	failIf(t, must(Rank(vars)) != 3 || must(NullspaceBasis(vars, out)) != 4, "pipe flow")
	for _, row := range out[4:] {
		for _, v := range row {
			failIf(t, v != 7, row)
		}
	}
	for _, bad := range [][][]int64{nil, basisBuffer(3, 7), {make([]int64, 6), make([]int64, 16), make([]int64, 16), make([]int64, 16)}} {
		_, err := NullspaceBasis(vars, bad)
		failIf(t, !errorMatches("InvalidInput:out", err), err)
	}
	_, err := NullspaceBasis(nil, nil)
	failIf(t, !errorMatches("InvalidInput:vars", err), err)
}

func TestNullspaceBasisGCDAndLCMCheckedArithmetic(t *testing.T) {
	for _, tc := range []struct{ a, b, gcd, lcm int64 }{{-6, 15, 3, 30}, {0, -4, 4, 0}, {0, 0, 0, 0}, {4, 6, 2, 12}, {-3, 5, 1, 15}, {0, 5, 5, 0}} {
		failIf(t, must(checkedGCD(tc.a, tc.b)) != tc.gcd || must(checkedLCM(tc.a, tc.b)) != tc.lcm, tc)
	}
	_, err := checkedGCD(math.MinInt64, 1)
	failIf(t, !errors.Is(err, ErrNoValue), err)
	for _, pair := range [][2]int64{{math.MinInt64, 2}, {math.MaxInt64, 3}} {
		_, err = checkedLCM(pair[0], pair[1])
		failIf(t, !errors.Is(err, ErrNoValue), err)
	}
}
