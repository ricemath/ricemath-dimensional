package dimensional

import (
	"errors"
	"math"
	"testing"
)

func massReplays[T Float](t *testing.T) {
	for _, tc := range []flowCase{{"schmidt", Schmidt[T], [3]int{}}, {"sherwood", Sherwood[T], [3]int{}}, {"lewis", Lewis[T], [3]int{}}, {"mass_peclet", MassPeclet[T], [3]int{}}} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay[T](t, tc.name, shape[T](tc.f))
			t.Logf("%s %s: %+v", fileOf[T](), tc.name, r)
			if r.rows == 0 {
				t.Fatal("no rows")
			}
		})
	}
}

func TestSchmidtSherwoodLewisMassPecletReplays(t *testing.T) {
	t.Run("f64", massReplays[float64])
	t.Run("f32", massReplays[float32])
}

func mass2Replays[T Float](t *testing.T) {
	file := "mass2.tsv"
	if is32[T]() {
		file = "mass2_f32.tsv"
	}
	got := generatedReplay[T](t, file, map[string]any{"damkohler": Damkohler[T], "thiele_modulus": ThieleModulus[T], "mass_stanton": MassStanton[T], "mass_biot": MassBiot[T]})
	rows := 0
	for name, c := range got {
		want := 10
		if name == "mass_stanton" {
			want = 9
		}
		if c[0] != want || c[2] != 3 {
			t.Errorf("%s counts %v", name, c)
		}
		rows += c[0]
	}
	if rows != 39 {
		t.Fatalf("rows %d want 39", rows)
	}
}

func TestDamkohlerThieleMassStantonMassBiotGeneratedRoutes(t *testing.T) {
	t.Run("f64", mass2Replays[float64])
	t.Run("f32", mass2Replays[float32])
}

func massIdentities[T Float](t *testing.T) {
	rho, v, l, mu, alpha, d := T(2.5), T(1.3), T(0.7), T(0.9), T(0.6), T(0.11)
	nu := T(mu / rho)
	sc := must(Schmidt(nu, d))
	near := func(a, b T) {
		if math.Abs(float64(a-b)) > 16*float64(epsilon[T]())*math.Max(math.Abs(float64(a)), math.Abs(float64(b))) {
			t.Fatal(a, b)
		}
	}
	near(sc, T(must(Lewis(alpha, d))*T(nu/alpha)))
	near(must(MassPeclet(v, l, d)), T(must(Reynolds(rho, v, l, mu))*sc))
	near(must(Sherwood(v, l, d)), must(MassPeclet(v, l, d)))
}

func TestMassIdentities(t *testing.T) {
	t.Run("f32", massIdentities[float32])
	t.Run("f64", massIdentities[float64])
}

func massProperties[T Float](t *testing.T) {
	for _, a := range []T{1.25, 2.5, 0.125} {
		phi := must(ThieleModulus(a, a, 1))
		if !bitsEqual(must(ThieleModulus(2*a, a, 1)), 2*phi) || !bitsEqual(must(ThieleModulus(a, 4*a, 1)), 2*phi) {
			t.Fatal("thiele scaling")
		}
		if !bitsEqual(must(Damkohler(a, 4*a, 2)), 4*must(Damkohler(a, a, 2))) || !bitsEqual(must(MassBiot(a, a, 2)), must(Sherwood(a, a, 2))) {
			t.Fatal("scaling")
		}
	}
	if must(Damkohler[T](0, 1, 1)) != 0 || must(ThieleModulus[T](0, 1, 1)) != 0 || must(ThieleModulus[T](1, 0, 1)) != 0 || must(MassStanton[T](0, 1)) != 0 || must(MassBiot[T](0, 1, 1)) != 0 {
		t.Fatal("zero")
	}
}

func TestMassProperties(t *testing.T) {
	t.Run("f64", massProperties[float64])
	t.Run("f32", massProperties[float32])
}

func TestMassInputRulesInSignatureOrder(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	for _, tc := range []struct {
		f    func() error
		name string
	}{
		{func() error { _, e := Schmidt(nan, 0); return e }, "nu"},
		{func() error { _, e := Schmidt(1.0, math.Copysign(0, -1)); return e }, "d"},
		{func() error { _, e := Lewis(float32(inf), 0); return e }, "alpha"},
		{func() error { _, e := Lewis(float32(1), float32(-inf)); return e }, "d"},
		{func() error { _, e := Sherwood(-1.0, 0, 0); return e }, "hm"},
		{func() error { _, e := Sherwood(0.0, 0, 0); return e }, "l"},
		{func() error { _, e := Sherwood(0.0, 1, 0); return e }, "d"},
		{func() error { _, e := MassPeclet(float32(-1), 0, 0); return e }, "v"},
		{func() error { _, e := MassPeclet(float32(0), 0, 0); return e }, "l"},
		{func() error { _, e := MassPeclet(float32(0), 1, float32(nan)); return e }, "d"},
		{func() error { _, e := ThieleModulus(-1.0, 0, 0); return e }, "l"},
		{func() error { _, e := ThieleModulus(0.0, -1, 0); return e }, "k"},
		{func() error { _, e := ThieleModulus(0.0, 0, 0); return e }, "d"},
		{func() error { _, e := Damkohler(-1.0, 1, 1); return e }, "k"},
		{func() error { _, e := MassStanton(0.0, 0); return e }, "v"},
		{func() error { _, e := MassBiot(0.0, 0, 1); return e }, "l"},
	} {
		var inv *InvalidInputError
		if err := tc.f(); !errors.As(err, &inv) || inv.Name != tc.name {
			t.Fatalf("%s: %v", tc.name, err)
		}
	}
	if y := must(Sherwood(math.Copysign(0, -1), 1, 1)); math.Float64bits(math.Abs(y)) != 0 {
		t.Fatal(y)
	}
}
