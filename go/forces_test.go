package dimensional

import (
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dimensional-rust/go/internal/fixture"
)

func forceCases[T Float]() []flowCase {
	weX, boX := 15, 12
	if is32[T]() {
		weX, boX = 17, 0
	}
	return []flowCase{
		{"strouhal", Strouhal[T], [3]int{25, 12, 13}},
		{"knudsen", Knudsen[T], [3]int{20, 8, 12}},
		{"weber", Weber[T], [3]int{33, 16, weX}},
		{"capillary", Capillary[T], [3]int{25, 12, 13}},
		{"bond", Bond[T], [3]int{33, 16, boX}},
	}
}

func forceReplays[T Float](t *testing.T) {
	for _, tc := range forceCases[T]() {
		t.Run(tc.name, func(t *testing.T) {
			r := replay[T](t, tc.name, shape[T](tc.f))
			t.Logf("%s %s: %+v", fileOf[T](), tc.name, r)
			if [3]int{r.rows, r.errorRows, r.xRows} != tc.counts {
				t.Fatalf("counts: %+v want %v", r, tc.counts)
			}
		})
	}
}

func TestStrouhalKnudsenWeberCapillaryBondReplays(t *testing.T) {
	t.Run("f64", forceReplays[float64])
	t.Run("f32", forceReplays[float32])
}

func supplementalCases[T Float]() []flowCase {
	return []flowCase{
		{"archimedes", Archimedes[T], [3]int{}},
		{"galilei", Galilei[T], [3]int{}},
		{"morton", Morton[T], [3]int{}},
		{"ohnesorge", Ohnesorge[T], [3]int{}},
		{"dean", Dean[T], [3]int{}},
		{"rossby", Rossby[T], [3]int{}},
		{"ekman", Ekman[T], [3]int{}},
		{"cauchy", Cauchy[T], [3]int{}},
		{"stokes_number", StokesNumber[T], [3]int{}},
		{"hartmann", Hartmann[T], [3]int{}},
	}
}

func supplementalReplays[T Float](t *testing.T) {
	for i, tc := range supplementalCases[T]() {
		t.Run(tc.name, func(t *testing.T) {
			file := fmt.Sprintf("../data/forces%d", 2+i/5)
			if is32[T]() {
				file += "_f32"
			}
			file += ".tsv"
			selected := selectRows(readRows(file, "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"), tc.name)
			rep, last := report{rows: len(selected)}, map[string][2]float64{}
			for _, r := range selected {
				a := mapped(must(fixture.Floats(r[1], ",")), func(v float64) T { return T(v) })
				got, e := shape[T](tc.f)(a, "")
				if r[2] != "-" {
					rep.errorRows++
					if !errorMatches(r[2], e) {
						t.Errorf("%s(%s): want %s got %v", tc.name, r[1], r[2], e)
					}
					continue
				}
				if e != nil {
					t.Errorf("%s: %v", r[1], e)
					continue
				}
				y := float64(got.(T))
				if r[7] == "up" {
					if previous, ok := last[r[8]]; ok && !(y > previous[0]) {
						t.Errorf("%s: route P not strictly increasing", r[1])
					}
				}
				floatChecks[T](r, y, &rep, last, func(ok bool, message string) {
					if !ok {
						t.Errorf("%s(%s): %s", tc.name, r[1], message)
					}
				})
			}
			t.Logf("%s %s: %+v", file, tc.name, rep)
			if rep.rows != 8 || rep.xRows < 2 {
				t.Fatalf("incomplete replay: %+v", rep)
			}
		})
	}
}

func TestArchimedesGalileiMortonOhnesorgeDeanRossbyEkmanCauchyStokesHartmannGeneratedRoutes(t *testing.T) {
	t.Run("f64", supplementalReplays[float64])
	t.Run("f32", supplementalReplays[float32])
}

func forceProperties[T Float](t *testing.T) {
	for _, tc := range []struct {
		f      any
		a      []T
		index  int
		factor T
	}{
		{Strouhal[T], []T{3, 0.7, 1.3}, 1, 2},
		{Knudsen[T], []T{0.3, 0.7}, 1, 0.5},
		{Weber[T], []T{1.2, 3, 0.7, 0.9}, 2, 2},
		{Bond[T], []T{1.2, 3, 0.7, 0.9}, 2, 4},
	} {
		f := shape[T](tc.f)
		a := must(f(tc.a, ""))
		tc.a[tc.index] *= 2
		b, e := f(tc.a, "")
		if e != nil {
			t.Fatal(e)
		}
		checkFlowValue(t, b.(T), e, T(a.(T)*tc.factor))
	}
	bo := must(Bond(T(1.2), 3, 0.7, 0.9))
	y, e := Bond(T(-1.2), 3, 0.7, 0.9)
	checkFlowValue(t, y, e, -bo)
	if !(bo > 0) {
		t.Fatal(bo)
	}
	for _, tc := range []struct {
		f any
		a []T
	}{
		{Strouhal[T], []T{0, 1, 2}},
		{Weber[T], []T{1, 0, 2, 3}},
		{Capillary[T], []T{1, 0, 2}},
		{Bond[T], []T{0, 1, 2, 3}},
		{Archimedes[T], []T{1, 0, 1, 1, 1}},
		{Morton[T], []T{1, 0, 1, 1, 1}},
		{Ohnesorge[T], []T{0, 1, 1, 1}},
		{Dean[T], []T{1, 0, 1, 1, 1}},
		{Rossby[T], []T{0, 1, 1}},
		{Ekman[T], []T{0, 1, 1}},
		{Cauchy[T], []T{1, 0, 1}},
		{StokesNumber[T], []T{0, 1, 1}},
		{Hartmann[T], []T{0, 1, 1, 1}},
	} {
		got, e := shape[T](tc.f)(tc.a, "")
		checkFlowValue(t, got.(T), e, 0)
	}
	ga, e := Galilei(T(1), 4, 1)
	checkFlowValue(t, ga, e, 64)
	if must(Archimedes(T(1), -1, 1, 1, 1)) >= 0 || must(Morton(T(1), 1, -1, 1, 1)) >= 0 {
		t.Fatal("lost sign")
	}
	ek := must(Ekman(T(3), 1, 1))
	y, e = Ekman(T(3), 1, 2)
	checkFlowValue(t, y, e, ek/4)
	h := must(Hartmann(T(1), 1, 1, 1))
	y, e = Hartmann(T(1), 2, 1, 1)
	checkFlowValue(t, y, e, 2*h)
	y, e = Hartmann(T(1), 1, 4, 1)
	checkFlowValue(t, y, e, 2*h)
	ro := must(Rossby(T(1.5), 0.75, 1.25))
	ek = must(Ekman(T(1.5*1.25), 0.75, 1.25))
	if math.Abs(float64(ro-ek)) > 1e-5*float64(ro) {
		t.Fatal(ro, ek)
	}
}

func TestForceProperties(t *testing.T) {
	t.Run("f64", forceProperties[float64])
	t.Run("f32", forceProperties[float32])
}

// Keep fixture error field spellings, including underscores, observable to callers.
func TestCauchyHartmannErrorNames(t *testing.T) {
	for _, tc := range []struct {
		f    func() error
		name string
	}{
		{func() error { _, e := Cauchy(1.0, 1, 0); return e }, "k_bulk"},
		{func() error { _, e := Hartmann(1.0, 1, -1, 1); return e }, "sigma_e"},
	} {
		if e := tc.f(); !errorMatches("InvalidInput:"+tc.name, e) || !strings.Contains(e.Error(), tc.name) {
			t.Fatalf("%s: %v", tc.name, e)
		}
	}
}
