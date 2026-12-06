//go:build cgo

package dimensionalcgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	d "github.com/ricemath/ricemath-dimensional-rust/go"
	"github.com/ricemath/ricemath-dimensional-rust/go/internal/fixture"
)

type pair struct{ go64, c64, go32, c32 any }

var functions = map[string]pair{
	"reynolds":           {d.Reynolds[float64], Reynolds, d.Reynolds[float32], ReynoldsF32},
	"reynolds_kinematic": {d.ReynoldsKinematic[float64], ReynoldsKinematic, d.ReynoldsKinematic[float32], ReynoldsKinematicF32},
	"mach":               {d.Mach[float64], Mach, d.Mach[float32], MachF32},
	"froude":             {d.Froude[float64], Froude, d.Froude[float32], FroudeF32},
	"euler":              {d.Euler[float64], Euler, d.Euler[float32], EulerF32},
	"strouhal":           {d.Strouhal[float64], Strouhal, d.Strouhal[float32], StrouhalF32},
	"knudsen":            {d.Knudsen[float64], Knudsen, d.Knudsen[float32], KnudsenF32},
	"weber":              {d.Weber[float64], Weber, d.Weber[float32], WeberF32},
	"capillary":          {d.Capillary[float64], Capillary, d.Capillary[float32], CapillaryF32},
	"bond":               {d.Bond[float64], Bond, d.Bond[float32], BondF32},
	"prandtl":            {d.Prandtl[float64], Prandtl, d.Prandtl[float32], PrandtlF32},
	"nusselt":            {d.Nusselt[float64], Nusselt, d.Nusselt[float32], NusseltF32},
	"biot":               {d.Biot[float64], Biot, d.Biot[float32], BiotF32},
	"peclet":             {d.Peclet[float64], Peclet, d.Peclet[float32], PecletF32},
	"stanton":            {d.Stanton[float64], Stanton, d.Stanton[float32], StantonF32},
	"fourier":            {d.Fourier[float64], Fourier, d.Fourier[float32], FourierF32},
	"schmidt":            {d.Schmidt[float64], Schmidt, d.Schmidt[float32], SchmidtF32},
	"sherwood":           {d.Sherwood[float64], Sherwood, d.Sherwood[float32], SherwoodF32},
	"lewis":              {d.Lewis[float64], Lewis, d.Lewis[float32], LewisF32},
	"mass_peclet":        {d.MassPeclet[float64], MassPeclet, d.MassPeclet[float32], MassPecletF32},
	"grashof":            {d.Grashof[float64], Grashof, d.Grashof[float32], GrashofF32},
	"rayleigh":           {d.Rayleigh[float64], Rayleigh, d.Rayleigh[float32], RayleighF32},
	"richardson":         {d.Richardson[float64], Richardson, d.Richardson[float32], RichardsonF32},
	"eckert":             {d.Eckert[float64], Eckert, d.Eckert[float32], EckertF32},
}

func invoke(f any, args []float64, narrow bool) (float64, error) {
	a := make([]reflect.Value, len(args))
	for i, v := range args {
		if narrow {
			a[i] = reflect.ValueOf(float32(v))
		} else {
			a[i] = reflect.ValueOf(v)
		}
	}
	r := reflect.ValueOf(f).Call(a)
	var err error
	if !r[1].IsNil() {
		var ok bool
		err, ok = r[1].Interface().(error)
		if !ok {
			return 0, fmt.Errorf("unexpected error result type: %T", r[1].Interface())
		}
	}
	return r[0].Convert(reflect.TypeFor[float64]()).Float(), err
}

func sameError(a, b error) bool {
	var x, y *d.InvalidInputError
	if errors.As(a, &x) {
		return errors.As(b, &y) && x.Name == y.Name
	}
	var n, m *d.NoValueError
	if errors.As(a, &n) {
		return errors.As(b, &m)
	}
	return a == nil && b == nil
}

func numeric(t testing.TB, text string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(text, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// Given every wrapped float and its fixture rows, both implementations meet the oracle bound and agree.
func TestFixtureAgreement(t *testing.T) {
	for _, narrow := range []bool{false, true} {
		file, eps, tiny := "values.tsv", 0x1p-52, 0x1p-1022
		if narrow {
			file, eps, tiny = "values_f32.tsv", 0x1p-23, 0x1p-126
		}
		table, err := fixture.Read("../../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		count, equal := map[string]int{}, 0
		for _, row := range table.Rows {
			p, ok := functions[row[0]]
			if !ok {
				continue
			}
			count[row[0]]++
			args, err := fixture.Floats(row[1], ",")
			if err != nil {
				t.Fatal(err)
			}
			gf, cf := p.go64, p.c64
			if narrow {
				gf, cf = p.go32, p.c32
			}
			g, ge := invoke(gf, args, narrow)
			c, ce := invoke(cf, args, narrow)
			if !sameError(ge, ce) {
				t.Fatalf("%s %s: Go %v C %v", row[0], row[1], ge, ce)
			}
			if row[2] != "-" {
				checkFixtureError(t, row[2], ce)
				continue
			}
			if ce != nil {
				t.Fatalf("%s: unexpected %v", row[0], ce)
			}
			oracle, bound := numeric(t, row[3]), numeric(t, row[5])*(eps*numeric(t, row[4])+tiny)
			if !(math.Abs(g-oracle) <= bound && math.Abs(c-oracle) <= bound && math.Abs(g-c) <= 2*bound) {
				t.Fatalf("%s(%s): Go %g C %g oracle %g bound %g", row[0], row[1], g, c, oracle, bound)
			}
			if math.Float64bits(g) == math.Float64bits(c) {
				equal++
			}
		}
		for name := range functions {
			if count[name] == 0 {
				t.Errorf("missing rows: %s", name)
			}
		}
		t.Logf("%s: %d rows with equal bits", file, equal)
	}
}

// Given eight simultaneous callers, every value and error belongs to its own call.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 100 {
				v := float64(i + 1)
				got, err := Mach(v, 2)
				if err != nil || got != v/2 {
					t.Errorf("caller %d: %g %v", i, got, err)
				}
				_, err = Reynolds(1, v, -1, 1)
				var bad *d.InvalidInputError
				if !errors.As(err, &bad) || bad.Name != "l" {
					t.Errorf("caller %d: %v", i, err)
				}
				a, c, name := float32(-i-1), float32(2), "v"
				if i%2 == 1 {
					a, c, name = float32(i+1), 0, "c"
				}
				_, err = MachF32(a, c)
				if !errors.As(err, &bad) || bad.Name != name {
					t.Errorf("caller %d f32: %v", i, err)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmarkVariables(b *testing.B) (vars []Dimension, out []int) {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/exact.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[0] != "default_repeating" || row[2] != "-" {
			continue
		}
		fields := strings.Split(row[1], ",")
		n, err := strconv.Atoi(fields[0])
		if err != nil {
			b.Fatal(err)
		}
		vars = make([]Dimension, n)
		for i := range vars {
			for j := range 7 {
				v, err := strconv.ParseInt(fields[1+7*i+j], 10, 32)
				if err != nil {
					b.Fatal(err)
				}
				vars[i].Exponents[j] = int32(v)
			}
		}
		return vars, make([]int, int(numeric(b, fields[len(fields)-1])))
	}
	b.Fatal("no default_repeating row")
	return nil, nil
}

func BenchmarkDefaultRepeatingGo(b *testing.B) {
	vars, out := benchmarkVariables(b)
	b.ResetTimer()
	for b.Loop() {
		if _, err := d.DefaultRepeating(vars, out); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkDefaultRepeatingCgo(b *testing.B) {
	vars, out := benchmarkVariables(b)
	b.ResetTimer()
	for b.Loop() {
		if _, err := DefaultRepeating(vars, out); err != nil {
			b.Fatal(err)
		}
	}
}

var catalogSink []d.Number

func BenchmarkCatalogGo(b *testing.B) {
	for b.Loop() {
		catalogSink = d.Catalog()
	}
}

func BenchmarkCatalogCgo(b *testing.B) {
	for b.Loop() {
		catalogSink = Catalog()
	}
}

func checkFixtureError(t *testing.T, want string, err error) {
	t.Helper()
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var bad *d.InvalidInputError
		if !errors.As(err, &bad) || bad.Name != name {
			t.Fatalf("expected %s got %v", want, err)
		}
	} else if !errors.Is(err, d.ErrNoValue) {
		t.Fatalf("expected no value got %v", err)
	}
}

// Given valid and invalid exact inputs, the adapters preserve pure Go results and error fields.
func TestExactAgreement(t *testing.T) {
	vars := []Dimension{d.NewDimension(0, 2, 0, 0, 0, 0, 0), d.NewDimension(0, 1, 0, 0, 0, 0, 0)}
	for _, tc := range []struct {
		c, g any
		args []any
	}{
		{Rank, d.Rank, []any{vars}},
		{Rank, d.Rank, []any{[]Dimension(nil)}},
		{ProductDimension, d.ProductDimension, []any{vars, []int64{2, -1}}},
		{ProductDimension, d.ProductDimension, []any{vars, []int64(nil)}},
		{DefaultRepeating, d.DefaultRepeating, []any{vars, make([]int, 2)}},
		{DefaultRepeating, d.DefaultRepeating, []any{vars, []int(nil)}},
		{NullspaceBasis, d.NullspaceBasis, []any{vars, [][]int64{make([]int64, 16)}}},
		{NullspaceBasis, d.NullspaceBasis, []any{vars, [][]int64{{}}}},
		{PiGroups, d.PiGroups, []any{vars, []int{0}, [][]Rational{make([]Rational, 16)}}},
		{PiGroups, d.PiGroups, []any{vars, []int{-1}, [][]Rational(nil)}},
		{ParseDimension, d.ParseDimension, []any{"L^2 T^-1"}},
		{ParseDimension, d.ParseDimension, []any{"invalid"}},
		{FormatDimension, d.FormatDimension, []any{vars[0], make([]byte, 3)}},
		{FormatDimension, d.FormatDimension, []any{vars[0], []byte(nil)}},
		{Find, d.Find, []any{"Re"}},
		{Find, d.Find, []any{"unknown"}},
		{Catalog, d.Catalog, nil},
	} {
		// Independent argument copies detect output writes as well as returned values.
		a, b := make([]reflect.Value, len(tc.args)), make([]reflect.Value, len(tc.args))
		for i, v := range tc.args {
			a[i] = reflect.ValueOf(v)
			b[i] = clone(reflect.ValueOf(v))
		}
		c, g := reflect.ValueOf(tc.c).Call(a), reflect.ValueOf(tc.g).Call(b)
		for i := range c {
			if c[i].Type().Implements(reflect.TypeFor[error]()) {
				var ce, ge error
				if !c[i].IsNil() {
					var ok bool
					ce, ok = c[i].Interface().(error)
					if !ok {
						t.Fatalf("unexpected error result type: %T", c[i].Interface())
					}
				}
				if !g[i].IsNil() {
					var ok bool
					ge, ok = g[i].Interface().(error)
					if !ok {
						t.Fatalf("unexpected error result type: %T", g[i].Interface())
					}
				}
				if !sameError(ce, ge) {
					t.Fatalf("exact errors: %v %v", ce, ge)
				}
			} else if !reflect.DeepEqual(c[i].Interface(), g[i].Interface()) {
				t.Fatalf("exact values: %v %v", c[i], g[i])
			}
		}
		for i := range a {
			if !reflect.DeepEqual(a[i].Interface(), b[i].Interface()) {
				t.Fatalf("output differs: %v %v", a[i], b[i])
			}
		}
	}
}

func clone(v reflect.Value) reflect.Value {
	if v.Kind() != reflect.Slice {
		return v
	}
	if v.IsNil() {
		return reflect.Zero(v.Type())
	}
	out := reflect.MakeSlice(v.Type(), v.Len(), v.Len())
	for i := range v.Len() {
		out.Index(i).Set(clone(v.Index(i)))
	}
	return out
}

func TestInvokeRejectsWrongErrorResult(t *testing.T) {
	// Given a malformed callback, when invoked, then its error result is checked.
	_, err := invoke(func(float64) (float64, string) {
		return 0, "invalid error type"
	}, []float64{1}, false)
	if err == nil || !strings.Contains(err.Error(), "unexpected error result type") {
		t.Fatalf("wrong error result was not rejected: %v", err)
	}
}
