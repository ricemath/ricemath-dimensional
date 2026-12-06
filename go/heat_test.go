package dimensional

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-dimensional-rust/go/internal/fixture"
)

// generatedReplay replays the named functions over a generated file of tests/data and returns per-function counts.
func generatedReplay[T Float](t *testing.T, file string, fns map[string]any) map[string][3]int {
	t.Helper()
	out := map[string][3]int{}
	last := map[string][2]float64{}
	for name, f := range fns {
		rep := report{}
		for _, r := range selectRows(readRows("../data/"+file, "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"), name) {
			rep.rows++
			a := mapped(must(fixture.Floats(r[1], ",")), func(v float64) T { return T(v) })
			got, e := shape[T](f)(a, "")
			if r[2] != "-" {
				rep.errorRows++
				if !errorMatches(r[2], e) {
					t.Errorf("%s(%s): want %s got %v", name, r[1], r[2], e)
				}
				continue
			}
			if e != nil {
				t.Errorf("%s(%s): %v", name, r[1], e)
				continue
			}
			value, ok := got.(T)
			if !ok {
				t.Fatalf("unexpected result type: %T", got)
			}
			floatChecks[T](r, float64(value), &rep, last, func(ok bool, m string) {
				if !ok {
					t.Errorf("%s(%s): %s", name, r[1], m)
				}
			})
		}
		t.Logf("%s %s: %+v", file, name, rep)
		out[name] = [3]int{rep.rows, rep.errorRows, rep.xRows}
	}
	return out
}

func heatReplays[T Float](t *testing.T) {
	fourX := 13
	if is32[T]() {
		fourX = 17
	}
	for _, tc := range []flowCase{
		{"prandtl", Prandtl[T], [3]int{25, 13, 12}},
		{"nusselt", Nusselt[T], [3]int{25, 12, 13}},
		{"biot", Biot[T], [3]int{25, 12, 13}},
		{"peclet", Peclet[T], [3]int{25, 12, 13}},
		{"stanton", Stanton[T], [3]int{32, 15, 17}},
		{"fourier", Fourier[T], [3]int{29, 12, fourX}},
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

func TestPrandtlNusseltBiotPecletStantonFourierAllRowsReplay(t *testing.T) {
	t.Run("f64", heatReplays[float64])
	t.Run("f32", heatReplays[float32])
}

func heat2Replays[T Float](t *testing.T) {
	file := "heat2.tsv"
	if is32[T]() {
		file = "heat2_f32.tsv"
	}
	got := generatedReplay[T](t, file, map[string]any{"jakob": Jakob[T], "stefan": Stefan[T], "graetz": Graetz[T], "boiling": Boiling[T]})
	rows := 0
	for _, c := range got {
		rows += c[0]
	}
	if rows != 37 {
		t.Fatalf("rows %d want 37", rows)
	}
}

func TestJakobStefanGraetzBoilingGeneratedReplays(t *testing.T) {
	t.Run("f64", heat2Replays[float64])
	t.Run("f32", heat2Replays[float32])
}

func bitsEqual[T Float](a, b T) bool {
	return math.Float64bits(float64(a)) == math.Float64bits(float64(b))
}

func heatProperties[T Float](t *testing.T) {
	for _, h := range []T{0, 1.3, 20} {
		if !bitsEqual(must(Nusselt(h, 0.7, 2.3)), must(Biot(h, 0.7, 2.3))) {
			t.Fatal("nusselt != biot", h)
		}
	}
	if !bitsEqual(T(must(Fourier[T](0.13, 3.7, 0.7))*0.25), must(Fourier[T](0.13, 3.7, 1.4))) {
		t.Fatal("fourier scaling")
	}
	for _, dt := range []T{-3.7, 0, 2.7} {
		if !bitsEqual(must(Jakob[T](1.3, dt, 4.1)), must(Stefan[T](1.3, dt, 4.1))) {
			t.Fatal("jakob != stefan", dt)
		}
	}
	if !bitsEqual(T(4*must(Graetz[T](1.3, 2.7, 3.1, 4.1))), must(Graetz[T](1.3, 5.4, 3.1, 4.1))) {
		t.Fatal("graetz scaling")
	}
	if must(Graetz[T](0, 1.3, 2.7, 4.1)) != 0 || must(Boiling[T](0, 1.3, 4.1)) != 0 {
		t.Fatal("zero")
	}
	rho, v, l, cp, mu, k, h := T(1.7), T(2.3), T(0.7), T(3.1), T(0.13), T(0.23), T(4.1)
	re, pr := must(Reynolds(rho, v, l, mu)), must(Prandtl(cp, mu, k))
	pe, st, nu := must(Peclet(v, l, T(k/T(rho*cp)))), must(Stanton(h, rho, v, cp)), must(Nusselt(h, l, k))
	tol := 8 * float64(epsilon[T]())
	if math.Abs(float64(pe-T(re*pr))) > tol*math.Abs(float64(pe)) || math.Abs(float64(st-nu/T(re*pr))) > tol*math.Abs(float64(st)) {
		t.Fatal("identities")
	}
}

func TestHeatProperties(t *testing.T) {
	t.Run("f64", heatProperties[float64])
	t.Run("f32", heatProperties[float32])
}

func heatInputRules[T Float](t *testing.T) {
	for _, tc := range []struct {
		f           any
		n           int
		first, zero string
	}{{Jakob[T], 3, "cp", "cp"}, {Stefan[T], 3, "cp", "cp"}, {Graetz[T], 4, "v", "d"}, {Boiling[T], 3, "q", "mass_flux"}} {
		for _, b := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -1} {
			a := make([]T, tc.n)
			for i := range a {
				a[i] = b
			}
			_, e := shape[T](tc.f)(a, "")
			var inv *InvalidInputError
			if !errors.As(e, &inv) || inv.Name != tc.first {
				t.Fatalf("%s with %v: %v", tc.first, b, e)
			}
		}
		_, e := shape[T](tc.f)(make([]T, tc.n), "")
		var inv *InvalidInputError
		if !errors.As(e, &inv) || inv.Name != tc.zero {
			t.Fatalf("zero %s: %v", tc.zero, e)
		}
	}
}

func TestHeatInputRulesInSignatureOrder(t *testing.T) {
	t.Run("f64", heatInputRules[float64])
	t.Run("f32", heatInputRules[float32])
	var inv *InvalidInputError
	if _, e := Prandtl(1.0, 1, 0); !errors.As(e, &inv) || inv.Name != "k" {
		t.Fatal(e)
	}
}
