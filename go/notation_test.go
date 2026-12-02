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
}
