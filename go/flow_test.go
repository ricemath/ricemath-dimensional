package dimensional

import (
	"errors"
	"math"
	"strings"
	"testing"
)

type flowCase struct {
	name   string
	f      any
	counts [3]int
}

func flowReplays[T Float](t *testing.T) {
	frX, weX, boX := 13, 15, 12
	if is32[T]() {
		frX, weX, boX = 17, 17, 0
	}
	for _, tc := range []flowCase{
		{"reynolds", Reynolds[T], [3]int{33, 16, 17}},
		{"reynolds_kinematic", ReynoldsKinematic[T], [3]int{25, 12, 13}},
		{"mach", Mach[T], [3]int{20, 7, 13}},
		{"froude", Froude[T], [3]int{28, 11, frX}},
		{"euler", Euler[T], [3]int{28, 11, 17}},
		{"strouhal", Strouhal[T], [3]int{25, 12, 13}},
		{"knudsen", Knudsen[T], [3]int{20, 8, 12}},
		{"weber", Weber[T], [3]int{33, 16, weX}},
		{"capillary", Capillary[T], [3]int{25, 12, 13}},
		{"bond", Bond[T], [3]int{33, 16, boX}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay[T](t, tc.name, shape[T](tc.f))
			t.Logf("%s %s: %+v", fileOf[T](), tc.name, r)
			if [3]int{r.rows, r.errorRows, r.xRows} != tc.counts {
				t.Fatalf("counts: %+v want %v", r, tc.counts)
			}
		})
	}
}

func TestReynoldsReynoldsKinematicMachFroudeEulerStrouhalKnudsenWeberCapillaryBondReplays(t *testing.T) {
	t.Run("f64", flowReplays[float64])
	t.Run("f32", flowReplays[float32])
}

func TestReynoldsCauchyHartmannInputRulesInSignatureOrder(t *testing.T) {
	for _, tc := range []struct {
		f    func() error
		name string
	}{
		{func() error { _, e := Reynolds(math.NaN(), -1, 0, 0); return e }, "rho"},
		{func() error { _, e := Reynolds(1.0, -1, 0, 0); return e }, "v"},
		{func() error { _, e := Reynolds(1.0, 0, 0, 0); return e }, "l"},
		{func() error { _, e := Reynolds(1.0, 0, 1, 0); return e }, "mu"},
		{func() error { _, e := Cauchy(1.0, 1, 0); return e }, "k_bulk"},
		{func() error { _, e := Hartmann(1.0, 1, -1, 1); return e }, "sigma_e"},
		{func() error { _, e := ReynoldsKinematic(float32(1), 1, float32(math.Inf(1))); return e }, "nu"},
		{func() error { _, e := Mach(1.0, math.Copysign(0, -1)); return e }, "c"},
		{func() error { _, e := Froude(1.0, 1, math.NaN()); return e }, "l"},
		{func() error { _, e := Euler(math.Inf(1), 1, 1); return e }, "dp"},
		{func() error { _, e := Euler(1.0, 1, 0); return e }, "v"},
	} {
		var invalid *InvalidInputError
		if err := tc.f(); !errors.As(err, &invalid) || invalid.Name != tc.name || !strings.Contains(err.Error(), tc.name) {
			t.Fatalf("%s: %v", tc.name, err)
		}
	}
}

func checkFlowValue[T Float](t *testing.T, got T, err error, want T) {
	t.Helper()
	if err != nil || math.Float64bits(float64(got)) != math.Float64bits(float64(want)) {
		t.Fatalf("got %v, %v; want %v", got, err, want)
	}
}

func TestFlowExactValuesAndSigns(t *testing.T) {
	y, e := Mach(170.0, 340)
	checkFlowValue(t, y, e, 0.5)
	y, e = Euler(-8.0, 2, 2)
	checkFlowValue(t, y, e, -1)
	y, e = Reynolds(1.0, 0, 1, 1)
	checkFlowValue(t, y, e, 0)
	_, e = Reynolds(float32(1e30), 1e30, 1, 1e-30)
	if !errors.Is(e, ErrNoValue) {
		t.Fatalf("overflow: %v", e)
	}
}

func TestFlowProperties(t *testing.T) {
	a := must(Reynolds(998.2, 1.5, 0.05, 1.002e-3))
	b := must(ReynoldsKinematic(1.5, 0.05, 1.002e-3/998.2))
	if math.Abs(a-b) > 8*float64(epsilon[float64]())*math.Max(math.Abs(a), math.Abs(b)) {
		t.Fatal(a, b)
	}
	f := must(Froude(2.0, 9.80665, 0.5))
	want := 4 / (9.80665 * 0.5)
	if math.Abs(f*f-want) > 8*float64(epsilon[float64]())*math.Max(f*f, want) {
		t.Fatal(f)
	}
	z, e := Mach(float32(0), 340)
	checkFlowValue(t, z, e, 0)
	y, e := Euler(0.0, 1, 2)
	checkFlowValue(t, y, e, 0)
}

func TestFlowPowersOfTwoAreExact(t *testing.T) {
	a := must(Reynolds(float32(1.2), 3, 0.7, 1.8e-5))
	b, e := Reynolds(float32(1.2), 6, 0.7, 1.8e-5)
	checkFlowValue(t, b, e, 2*a)
	c := must(Euler(150.0, 1.2, 3))
	d, e := Euler(150.0, 1.2, 6)
	checkFlowValue(t, d, e, 0.25*c)
}
