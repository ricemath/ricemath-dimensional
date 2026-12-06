package dimensional

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dimensional-rust/go/internal/fixture"
)

type report struct {
	rows, errorRows, xRows int
	worst                  float64
}

// fileOf selects the fixture for the target precision, including named float types.
func fileOf[T Float]() string {
	return map[bool]string{true: "values_f32.tsv", false: "values.tsv"}[is32[T]()]
}

func must[V any](v V, e error) V {
	if e != nil {
		panic(e)
	}
	return v
}

func require(ok bool) {
	if !ok {
		panic("invalid fixture or decoder probe")
	}
}

func readRows(file, columns string) [][]string {
	table := must(fixture.Read("../tests/fixtures/" + file))
	require(strings.Join(table.Columns, "\t") == columns)
	return table.Rows
}

func rows[T Float]() [][]string {
	return readRows(fileOf[T](), "function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
}
func exactRows() [][]string { return readRows("exact.tsv", "function\targs\terror\tvalue\tx") }
func mapped[A, B any](a []A, f func(A) B) []B {
	b := make([]B, len(a))
	for i, v := range a {
		b[i] = f(v)
	}
	return b
}

func ints(s string) []int64 {
	return mapped(strings.Split(s, ","), func(v string) int64 { return must(strconv.ParseInt(v, 10, 64)) })
}

func variables(s string) (dimensions []Dimension, exponents []int64) {
	v := ints(s)
	n := v[0]
	require(n >= 0 && n <= int64((len(v)-1)/7))
	d := make([]Dimension, int(n))
	for i := range d {
		for j := range 7 {
			x := v[1+7*i+j]
			if x < math.MinInt32 || x > math.MaxInt32 {
				panic("exponent out of range")
			}
			d[i].Exponents[j] = int32(x)
		}
	}
	return d, v[1+7*n:]
}

func join[D any](items []D) string {
	return strings.Join(mapped(items, func(v D) string { return fmt.Sprint(v) }), ",")
}
func number(s string) float64 { return must(strconv.ParseFloat(s, 64)) }

func errorMatches(want string, got error) bool {
	var invalid *InvalidInputError
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		return errors.As(got, &invalid) && invalid.Name == name
	}
	return errors.Is(got, ErrNoValue)
}

// floatChecks applies O: k*(eps*scale+tiny), X: bound+abs(x-o), P: twice the larger consecutive bound; NaN fails.
func floatChecks[T Float](r []string, y float64, rep *report, last map[string][2]float64, check func(bool, string)) {
	o, scale, k := number(r[3]), number(r[4]), number(r[5])
	tiny := map[bool]float64{true: 0x1p-126, false: 0x1p-1022}[is32[T]()]
	unit := float64(epsilon[T]())*scale + tiny
	bound := k * unit
	delta := math.Abs(y - o)
	rep.worst = math.Max(rep.worst, delta/unit)
	check(delta <= bound, fmt.Sprintf("route O: got %g oracle %g bound %g", y, o, bound))
	if r[6] != "-" {
		rep.xRows++
		x := number(r[6])
		check(math.Abs(y-x) <= bound+math.Abs(x-o), "route X")
	}
	if r[7] == "up" {
		p, ok := last[r[8]]
		check(!ok || p[0]-y <= 2*math.Max(bound, p[1]), "route P: not up")
		last[r[8]] = [2]float64{y, bound}
	}
}

// replay aggregates failures as "failed rows", rejects missing functions, and reports counts and worst O error/(eps*scale+tiny); float rows precede exact O/X text checks.
func replay[T Float](t interface{ Errorf(string, ...any) }, function string, f func([]T, string) (any, error)) report {
	file, selected := fileOf[T](), selectRows(rows[T](), function)
	exact := len(selected) == 0
	if exact {
		file = "exact.tsv"
		selected = selectRows(exactRows(), function)
	}
	rep := report{rows: len(selected)}
	at, failures := "", []string{}
	check := func(ok bool, message string) {
		if !ok {
			failures = append(failures, at+message)
		}
	}
	last := map[string][2]float64{}
	for _, r := range selected {
		a := []T{}
		if !exact {
			a = mapped(must(fixture.Floats(r[1], ",")), func(v float64) T { return T(v) })
		}
		got, e := f(a, r[1])
		y, isFloat := got.(T)
		text, isText := got.(string)
		at = fmt.Sprintf("%s %s(%s): ", file, function, r[1])
		switch {
		case r[2] != "-":
			rep.errorRows++
			check(errorMatches(r[2], e), fmt.Sprintf("expected %s got %v", r[2], e))
		case e != nil || (exact && !isText) || (!exact && !isFloat):
			check(false, fmt.Sprintf("wrong kind of result: %+v %v", got, e))
		case exact:
			check(text == r[3], fmt.Sprintf("route O: got %q oracle %q", text, r[3]))
			if r[4] != "-" {
				rep.xRows++
				check(text == r[4] || strings.HasPrefix(text, r[4]+","), "route X")
			}
		default:
			floatChecks[T](r, float64(y), &rep, last, check)
		}
	}
	check(rep.rows > 0, "no rows of "+function)
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	return rep
}

// shape adapts a float function of any fixed arity to fixture arguments of type T.
func shape[T Float](f any) func([]T, string) (any, error) {
	return func(a []T, _ string) (any, error) {
		v := reflect.ValueOf(f).Call(mapped(a, func(x T) reflect.Value { return reflect.ValueOf(x) }))
		var err error
		if !v[1].IsNil() {
			var ok bool
			err, ok = v[1].Interface().(error)
			if !ok {
				return nil, fmt.Errorf("unexpected error result type: %T", v[1].Interface())
			}
		}
		return v[0].Interface(), err
	}
}

func selectRows(all [][]string, function string) [][]string {
	return slices.DeleteFunc(all, func(r []string) bool { return r[0] != function })
}

func TestShapeRejectsWrongErrorResult(t *testing.T) {
	// Given a malformed callback, when adapted, then its error result is checked.
	_, err := shape[float64](func(float64) (float64, any) {
		return 0, "invalid error type"
	})([]float64{1}, "")
	if err == nil || !strings.Contains(err.Error(), "unexpected error result type") {
		t.Fatalf("wrong error result was not rejected: %v", err)
	}
}

func TestEchelonValueAccessPreserved(t *testing.T) {
	// Given a zero or copied echelon, when read, then its value access remains stable.
	var zero Echelon
	if zero.Rank() != 0 || zero.Variables() != 0 || len(zero.Pivots()) != 0 || zero.Entry(0, 0) != RationalFromInt(0) {
		t.Fatal("zero echelon changed")
	}
	vars := []Dimension{NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(0, 0, 1, 0, 0, 0, 0)}
	original := must(NewEchelon(vars))
	copied := original
	pivots := copied.Pivots()
	pivots[0] = 15
	vars[0] = NewDimension(1, 0, 0, 0, 0, 0, 0)
	_ = must(NewEchelon(vars))
	if original.Entry(0, 0) != RationalFromInt(1) || copied.Entry(0, 0) != original.Entry(0, 0) || original.Pivots()[0] != 0 {
		t.Fatal("echelon value changed through a copy or independent construction")
	}
}
