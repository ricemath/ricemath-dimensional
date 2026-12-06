package dimensional

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func catalogText(n *Number) string {
	f := mapped(n.Factors, func(v Factor) string {
		return fmt.Sprintf("%s:%d:%s", v.Name, v.Exponent, join(v.Dimension.Exponents[:]))
	})
	return fmt.Sprintf("%s|%s|%s|%s|%d|%s", n.Symbol, n.Name, n.Function, n.Definition, n.Denominator, strings.Join(f, ";"))
}

func checkedReplay[T Float](t *testing.T, name string, f func([]T, string) (any, error), n, b, x int) {
	r := replay(t, name, f)
	t.Logf("%s: %+v", name, r)
	if is32[T]() && x > 0 {
		x += 4
	}
	failIf(t, r.rows != n || r.errorRows != b || r.xRows != x, r)
}

func part3Replay[T Float](t *testing.T) {
	checkedReplay(t, "grashof", shape[T](Grashof[T]), 36, 20, 11)
	checkedReplay(t, "rayleigh", shape[T](Rayleigh[T]), 40, 24, 11)
	checkedReplay(t, "richardson", shape[T](Richardson[T]), 36, 19, 12)
	checkedReplay(t, "eckert", shape[T](Eckert[T]), 27, 11, 12)
	checkedReplay(t, "catalog", func(_ []T, s string) (any, error) { return catalogText(&Catalog()[ints(s)[0]]), nil }, 23, 0, 0)
	checkedReplay(t, "find", func(_ []T, s string) (any, error) {
		n, e := Find(s)
		if e != nil {
			return nil, e
		}
		return n.Function, nil
	}, 29, 6, 0)
}
func TestCatalogConvectionReplay(t *testing.T) { part3Replay[float64](t); part3Replay[float32](t) }
func TestCatalogFactorsAndFind(t *testing.T) {
	entries := Catalog()
	failIf(t, len(entries) != 23, len(entries))
	for i, n := range entries {
		got, e := Find(n.Symbol)
		failIf(t, e != nil || got != &entries[i], got, e)
		names := map[string]bool{}
		var sum Dimension
		for _, f := range n.Factors {
			failIf(t, names[f.Name], f)
			names[f.Name] = true
			sum = must(sum.Product(must(f.Dimension.Power(f.Exponent))))
		}
		failIf(t, !sum.IsDimensionless(), n)
	}
	failIf(t, must(Find("Fr")).Denominator != 2, "Fr denominator")
	for _, s := range []string{"re", "RE", " Re", "Re ", "", "unknown"} {
		_, e := Find(s)
		failIf(t, !errorMatches("InvalidInput:symbol", e), e)
	}
}

func scaledCheck[T Float](t *testing.T, want, tolerance T) func(T, error) {
	return func(v T, e error) {
		within := abs(v-want) <= tolerance
		failIf(t, e != nil || !within || (tolerance == 0 && math.Signbit(float64(v)) != math.Signbit(float64(want))), v, e)
	}
}

func TestScaledExactCases(t *testing.T) {
	scaledCheck(t, 6.0, 0)(ratio([]float64{3, 4}, []float64{2}))
	scaledCheck(t, -12.0, 0)(ratio([]float64{-3}, []float64{.5, .5}))
	scaledCheck(t, 0.0, 0)(ratio([]float64{0, 1e300}, []float64{1e-300}))
	scaledCheck(t, 3.0, 0)(sqrtRatio([]float64{2, 4.5}, []float64{1}))
	scaledCheck(t, 2.0, 0)(sqrtRatio([]float64{8}, []float64{2}))
}

func TestScaledNoIntermediateOverflow(t *testing.T) {
	scaledCheck(t, float32(1e35), 1e35*4*epsilon[float32]())(ratio([]float32{1e30, 1e30, 1}, []float32{1e25}))
	scaledCheck(t, float32(1e-25), 1e-25*4*epsilon[float32]())(ratio([]float32{1e-30, 1e-30}, []float32{1e-35}))
	scaledCheck(t, float32(1e10), 1e10*4*epsilon[float32]())(sqrtRatio([]float32{1e30, 1e30}, []float32{1e20, 1e20}))
	_, e := ratio([]float32{1e30, 1e30}, []float32{1})
	failIf(t, !errors.Is(e, ErrNoValue), e)
}

type replayCapture []string

func (c *replayCapture) Errorf(f string, a ...any) {
	*c = append(*c, fmt.Sprintf(f, a...))
}

func TestReplayRejectsWrongValues(t *testing.T) {
	d, rest := variables("2,1,-1,-2,0,0,0,0,0,1,0,0,0,0,0,5,-6")
	failIf(t, d[0] != NewDimension(1, -1, -2, 0, 0, 0, 0) || d[1] != NewDimension(0, 1, 0, 0, 0, 0, 0) || join(rest) != "5,-6" || join([]Rational{RationalFromInt(1), must(NewRational(-1, 2))}) != "1,-1/2" || join(ints("3,-4")) != "3,-4", "decoders")
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &replayCapture{}
		replay(c, "grashof", shape[float64](func(g, b, d, l, n float64) (float64, error) { v, e := Grashof(g, b, d, l, n); return v * factor, e }))
		failIf(t, len(*c) != 1 || !strings.HasPrefix((*c)[0], "failed rows"), *c)
	}
	c := &replayCapture{}
	replay(c, "absent", shape[float64](Eckert[float64]))
	failIf(t, len(*c) != 1, *c)
}

func TestReplayDecodersRejectMalformedNumbers(t *testing.T) {
	// Given malformed numeric fields, when decoded, then errors stop the replay.
	for _, tc := range []struct {
		name string
		run  func()
	}{
		{"integer syntax", func() { ints("1,not-an-integer") }},
		{"integer overflow", func() { ints("9223372036854775808") }},
		{"float syntax", func() { number("not-a-float") }},
		{"float overflow", func() { number("1e9999") }},
		{"dimension overflow", func() { variables("1,2147483648,0,0,0,0,0,0") }},
	} {
		t.Run(tc.name, func(t *testing.T) {
			defer func() {
				if recover() == nil {
					t.Fatal("malformed fixture number was accepted")
				}
			}()
			tc.run()
		})
	}
}

func TestReplayRejectsWrongResultKinds(t *testing.T) {
	// Given fixture rows, when a callback returns the wrong type, then replay reports failure.
	for _, name := range []string{"grashof", "catalog"} {
		t.Run(name, func(t *testing.T) {
			c := &replayCapture{}
			replay[float64](c, name, func(_ []float64, _ string) (any, error) {
				return nil, nil
			})
			if len(*c) != 1 || !strings.Contains((*c)[0], "wrong kind of result") {
				t.Fatalf("wrong result kind was not rejected: %v", *c)
			}
		})
	}
}
