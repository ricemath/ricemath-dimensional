package dimensional

import "testing"

func TestParseDimensionGrammarAndFormatDimensionBuffers(t *testing.T) {
	for _, text := range []string{"M*L^-1*T^-2", "M L^-1 T^-2", "·* M··L^-1* T^-2 ·", "Theta^+01 Θ^-1", "1"} {
		d := must(ParseDimension(text))
		canonical := must(FormatDimension(d, make([]byte, 140)))
		failIf(t, must(ParseDimension(canonical)) != d, text)
		_, err := FormatDimension(d, make([]byte, len(canonical)-1))
		failIf(t, !errorMatches("InvalidInput:buf", err), err)
	}
	for _, text := range []string{"", " *· ", "1 M", "M 1", "1 1", "M\tL", "M/L", "M.L", "m", "θ", "M^", "M^+", "M^--1", "M^１", "M^1^2", "M^2147483648", "M^-2147483649", "M\nL", "M^ 1", "\xff"} {
		_, err := ParseDimension(text)
		failIf(t, !errorMatches("InvalidInput:text", err), text, err)
	}
	for _, text := range []string{"M^2147483647 M", "M^-2147483648 M^-1"} {
		_, err := ParseDimension(text)
		failIf(t, !errorMatches("NoValue", err), text, err)
	}
}
