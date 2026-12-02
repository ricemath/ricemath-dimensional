package dimensional

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func catalogText(n Number) string {
	f := make([]string, len(n.Factors))
	for i, v := range n.Factors {
		f[i] = fmt.Sprintf("%s:%d:%s", v.Name, v.Exponent, join(v.Dimension.Exponents[:]))
	}
	return fmt.Sprintf("%s|%s|%s|%s|%d|%s", n.Symbol, n.Name, n.Function, n.Definition, n.Denominator, strings.Join(f, ";"))
}

func part3Replay[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name          string
		f             func([]T, string) (out[T], error)
		count, bad, x int
	}{
		{"grashof", shape5(Grashof[T]), 36, 20, 11},
		{"rayleigh", shape6(Rayleigh[T]), 40, 24, 11},
		{"richardson", shape5(Richardson[T]), 36, 19, 12},
		{"eckert", shape3(Eckert[T]), 27, 11, 12},
		{"catalog", func(_ []T, s string) (out[T], error) {
			return out[T]{text: catalogText(Catalog()[ints(s)[0]]), exact: true}, nil
		}, 23, 0, 0},
		{"find", func(_ []T, s string) (out[T], error) {
			n, e := Find(s)
			if e != nil {
				return out[T]{}, e
			}
			return out[T]{text: n.Function, exact: true}, nil
		}, 29, 6, 0},
	} {
		r := replay(t, tc.name, tc.f)
		t.Logf("%s: %+v", tc.name, r)
		x := tc.x
		if is32[T]() && x > 0 {
			x += 4
		}
		failIf(t, r.rows != tc.count || r.errorRows != tc.bad || r.xRows != x, r)
		if tc.x > 0 {
			total += r.rows
		}
	}
	failIf(t, total != 139, total)
}
func TestCatalogConvectionReplay(t *testing.T) { part3Replay[float64](t); part3Replay[float32](t) }
func TestCatalogFactorsAndFind(t *testing.T) {
	entries := Catalog()
	failIf(t, len(entries) != 23, len(entries))
	symbols := map[string]bool{}
	for i, n := range entries {
		failIf(t, symbols[n.Symbol], n.Symbol)
		symbols[n.Symbol] = true
		got, e := Find(n.Symbol)
		failIf(t, e != nil || got != &entries[i], got, e)
		names := map[string]bool{}
		var sum Dimension
		for _, f := range n.Factors {
			failIf(t, names[f.Name], f)
			names[f.Name] = true
			d, e := f.Dimension.Power(f.Exponent)
			failIf(t, e != nil, e)
			sum, e = sum.Product(d)
			failIf(t, e != nil, e)
		}
		failIf(t, !sum.IsDimensionless(), n)
	}
	fr, e := Find("Fr")
	failIf(t, e != nil || fr.Denominator != 2, fr, e)
	for _, s := range []string{"re", "RE", " Re", "Re ", "", "unknown"} {
		_, e := Find(s)
		var bad *InvalidInputError
		failIf(t, !errors.As(e, &bad) || bad.Name != "symbol", e)
	}
}

func scaledCheck[T Float](t *testing.T, want, tolerance T) func(T, error) {
	return func(v T, e error) {
		failIf(t, !(e == nil && abs(v-want) <= tolerance) || (tolerance == 0 && math.Signbit(float64(v)) != math.Signbit(float64(want))), v, e)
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

type replayCapture struct{ messages []string }

func (c *replayCapture) Errorf(f string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, a...))
}

func TestReplayRejectsWrongValues(t *testing.T) {
	v, e := shape2(func(a, b float64) (float64, error) { return a + b, nil })([]float64{1, 2}, "")
	failIf(t, e != nil || v.value != 3, v, e)
	v, e = shape4(func(a, b, c, d float64) (float64, error) { return a + b + c + d, nil })([]float64{1, 2, 3, 4}, "")
	failIf(t, e != nil || v.value != 10, v, e)
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &replayCapture{}
		replay(c, "grashof", shape5(func(g, b, d, l, n float64) (float64, error) { v, e := Grashof(g, b, d, l, n); return v * factor, e }))
		failIf(t, len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows"), c.messages)
	}
	c := &replayCapture{}
	replay(c, "absent", shape3(Eckert[float64]))
	failIf(t, len(c.messages) != 1, c.messages)
}
