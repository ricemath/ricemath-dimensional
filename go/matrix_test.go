package dimensional

import (
	"errors"
	"math"
	"slices"
	"strconv"
	"testing"
)

func TestRankProductDimensionFormatDimensionParseDimensionNullspaceBasisReplays(t *testing.T) {
	for _, tc := range []struct {
		name            string
		rows, errors, x int
	}{{"rank", 26, 4, 22}, {"product_dimension", 89, 26, 42}, {"format_dimension", 30, 10, 0}, {"parse_dimension", 37, 13, 0}, {"nullspace_basis", 64, 24, 40}} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay[float64](t, tc.name, func(_ []float64, s string) (any, error) {
				if tc.name == "parse_dimension" {
					d, err := ParseDimension(s)
					return join(d.Exponents[:]), err
				}
				if tc.name == "format_dimension" {
					vars, rest := variables("1," + s)
					return FormatDimension(vars[0], make([]byte, int(rest[0])))
				}
				vars, rest := variables(s)
				switch tc.name {
				case "rank":
					n, err := Rank(vars)
					return strconv.Itoa(n), err
				case "product_dimension":
					d, err := ProductDimension(vars, rest)
					return join(d.Exponents[:]), err
				default:
					out := basisBuffer(int(rest[0]), 0)
					k, err := NullspaceBasis(vars, out)
					text := []int64{int64(k)}
					for _, row := range out[:k] {
						text = append(text, row[:len(vars)]...)
					}
					return join(text), err
				}
			})
			failIf(t, r.rows != tc.rows || r.errorRows != tc.errors || r.xRows != tc.x, r)
			t.Logf("%s: %+v", tc.name, r)
		})
	}
}

func TestEchelonRankAndProductDimension(t *testing.T) {
	vars := []Dimension{NewDimension(0, 0, 1, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(1, 0, 0, 0, 0, 0, 0), NewDimension(0, 1, -2, 0, 0, 0, 0)}
	e := must(NewEchelon(vars))
	failIf(t, e.Rank() != 3 || e.Variables() != 4 || !slices.Equal(e.Pivots(), []int{0, 1, 2}), e)
	for row, want := range []int64{-2, 1, 0} {
		failIf(t, e.Entry(row, 3) != RationalFromInt(want), row)
	}
	failIf(t, e.Entry(9, 0) != RationalFromInt(0), "outside storage")
	for _, v := range [][]Dimension{nil, make([]Dimension, 17), {NewDimension(0, 17, 0, 0, 0, 0, 0)}, {NewDimension(math.MinInt32, 0, 0, 0, 0, 0, 0)}} {
		_, err := Rank(v)
		var invalid *InvalidInputError
		failIf(t, !errors.As(err, &invalid) || invalid.Name != "vars", err)
		_, err = ProductDimension(v, nil)
		failIf(t, !errorMatches("InvalidInput:vars", err), err)
	}
	failIf(t, must(ProductDimension(vars[:2], []int64{-1, 1})) != NewDimension(0, 1, -1, 0, 0, 0, 0), "speed")
}
