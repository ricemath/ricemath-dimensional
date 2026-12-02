package dimensional

import (
	"errors"
	"math"
	"testing"
)

func TestFormatDimensionReplay(t *testing.T) {
	r := replay[float64](t, "format_dimension", func(_ []float64, s string) (any, error) {
		v := ints(s)
		var d Dimension
		for i := range d.Exponents {
			value := v[i]
			if value < math.MinInt32 || value > math.MaxInt32 {
				t.Fatal("fixture exponent outside int32")
			}
			d.Exponents[i] = int32(value)
		}
		return FormatDimension(d, make([]byte, int(v[7])))
	})
	failIf(t, r.rows != 30 || r.errorRows != 10 || r.xRows != 0, r)
	t.Logf("format_dimension: %+v", r)
}

func TestParseDimensionReplay(t *testing.T) {
	r := replay[float64](t, "parse_dimension", func(_ []float64, s string) (any, error) {
		d, err := ParseDimension(s)
		return join(d.Exponents[:]), err
	})
	failIf(t, r.rows != 37 || r.errorRows != 13 || r.xRows != 0, r)
	t.Logf("parse_dimension: %+v", r)
}

func TestFormatDimensionRoundTripAndBufferBoundaries(t *testing.T) {
	dimensions := []Dimension{{}, NewDimension(math.MaxInt32, math.MinInt32, 0, 1, -1, 7, -7), {Exponents: [7]int32{math.MinInt32, math.MinInt32, math.MinInt32, math.MinInt32, math.MinInt32, math.MinInt32, math.MinInt32}}}
	dimensions = append(dimensions, NewDimension(0, 2, 0, 0, 0, 0, 0), NewDimension(0, 3, 0, 0, 0, 0, 0), NewDimension(1, 2, -2, 0, 0, 0, 0), NewDimension(1, 2, -3, 0, 0, 0, 0))
	for _, n := range Catalog() {
		for _, f := range n.Factors {
			dimensions = append(dimensions, f.Dimension)
		}
	}
	for axis := range 7 {
		var d Dimension
		d.Exponents[axis] = 1
		dimensions = append(dimensions, d)
	}
	for _, d := range dimensions {
		buf := make([]byte, 140)
		text := must(FormatDimension(d, buf))
		failIf(t, must(ParseDimension(text)) != d || must(FormatDimension(d, make([]byte, len(text)))) != text, d)
		_, err := FormatDimension(d, make([]byte, len(text)-1))
		var invalid *InvalidInputError
		failIf(t, !errors.As(err, &invalid) || invalid.Name != "buf" || invalid.Reason != "is too short for the text", err)
		failIf(t, string(buf[:len(text)]) != text, "buffer")
	}
}

func TestParseDimensionSeparatorsAndTemperatureAliases(t *testing.T) {
	for _, text := range []string{"M*L^-1*T^-2", "M L^-1 T^-2", "  M  L^-1 T^-2 ", "·* M··L^-1* T^-2 ·"} {
		failIf(t, must(ParseDimension(text)) != NewDimension(1, -1, -2, 0, 0, 0, 0), text)
	}
	for _, text := range []string{"Theta", "Θ"} {
		failIf(t, must(ParseDimension(text)) != NewDimension(0, 0, 0, 0, 1, 0, 0), text)
	}
	for _, text := range []string{"Theta^+01 Θ^-1", "I^-1 I", " *1· "} {
		failIf(t, !must(ParseDimension(text)).IsDimensionless(), text)
	}
	failIf(t, must(ParseDimension("L L L")) != NewDimension(0, 3, 0, 0, 0, 0, 0), "volume")
}

func TestParseDimensionInvalidGrammarAndCheckedSums(t *testing.T) {
	for _, text := range []string{"", " *· ", "1 M", "M 1", "1 1", "M\tL", "M/L", "M.L", "m", "θ", "M^", "M^+", "M^--1", "M^１", "M^1^2", "M^2147483648", "M^-2147483649", "M\nL", "M^ 1", "\xff"} {
		_, err := ParseDimension(text)
		failIf(t, !errorMatches("InvalidInput:text", err), text, err)
	}
	for _, text := range []string{"M^2147483647 M", "M^-2147483648 M^-1"} {
		_, err := ParseDimension(text)
		failIf(t, !errors.Is(err, ErrNoValue), text, err)
	}
}
