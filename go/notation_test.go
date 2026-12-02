package dimensional

import (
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
