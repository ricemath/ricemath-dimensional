package dimensional

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"

	"github.com/ricemath/ricemath-dimensional-rust/go/internal/fixture"
)

type (
	out[T Float] struct {
		value T
		text  string
		exact bool
	}
	report struct {
		rows, errorRows, xRows int
		worst                  float64
	}
	replayTester interface{ Errorf(string, ...any) }
)

// fileOf selects the fixture for the target precision, including named float types.
func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func readRows(file, columns string) [][]string {
	table, e := fixture.Read("../tests/fixtures/" + file)
	if e != nil {
		panic(e)
	}
	if strings.Join(table.Columns, "\t") != columns {
		panic("fixture column line: " + file)
	}
	return table.Rows
}

func rows[T Float]() [][]string {
	return readRows(fileOf[T](), "function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
}
func exactRows() [][]string { return readRows("exact.tsv", "function\targs\terror\tvalue\tx") }
func ints(s string) []int64 {
	p := strings.Split(s, ",")
	v := make([]int64, len(p))
	for i, s := range p {
		n, e := strconv.ParseInt(s, 10, 64)
		if e != nil {
			panic(e)
		}
		v[i] = n
	}
	return v
}

func variables(s string) ([]Dimension, []int64) {
	v := ints(s)
	n := v[0]
	if n < 0 || n > int64((len(v)-1)/7) {
		panic("invalid variable count")
	}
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
	p := make([]string, len(items))
	for i, v := range items {
		p[i] = fmt.Sprint(v)
	}
	return strings.Join(p, ",")
}

func number(s string) float64 {
	v, ok, e := fixture.Float(s)
	if e != nil || !ok {
		panic("bad number: " + s)
	}
	return v
}

func errorMatches(want string, got error) bool {
	var invalid *InvalidInputError
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		return errors.As(got, &invalid) && invalid.Name == name
	}
	return errors.Is(got, ErrNoValue)
}

func checkDecoders() {
	d, rest := variables("2,1,-1,-2,0,0,0,0,0,1,0,0,0,0,0,5,-6")
	half, e := NewRational(-1, 2)
	if e != nil || d[0] != NewDimension(1, -1, -2, 0, 0, 0, 0) || d[1] != NewDimension(0, 1, 0, 0, 0, 0, 0) || join(rest) != "5,-6" || join([]Rational{RationalFromInt(1), half}) != "1,-1/2" || join(ints("3,-4")) != "3,-4" {
		panic("decoder probe")
	}
}

// floatChecks applies O: k*(eps*scale+tiny), X: bound+abs(x-o), and P:
// a decrease may not exceed twice the larger of consecutive bounds. NaN fails.
func floatChecks[T Float](r []string, y float64, rep *report, last map[string][2]float64) []string {
	o, scale, k := number(r[3]), number(r[4]), number(r[5])
	tiny := 0x1p-1022
	if is32[T]() {
		tiny = 0x1p-126
	}
	unit := float64(epsilon[T]())*scale + tiny
	bound := k * unit
	delta := math.Abs(y - o)
	rep.worst = math.Max(rep.worst, delta/unit)
	failures := make([]string, 0, 3)
	if !(delta <= bound) {
		failures = append(failures, fmt.Sprintf("route O: got %g oracle %g bound %g", y, o, bound))
	}
	if r[6] != "-" {
		rep.xRows++
		x := number(r[6])
		if !(math.Abs(y-x) <= bound+math.Abs(x-o)) {
			failures = append(failures, "route X")
		}
	}
	if r[7] == "up" {
		if p, ok := last[r[8]]; ok && !(p[0]-y <= 2*math.Max(bound, p[1])) {
			failures = append(failures, "route P: not up")
		}
		last[r[8]] = [2]float64{y, bound}
	}
	return failures
}

func exactChecks(r []string, s string, rep *report) []string {
	failures := make([]string, 0, 2)
	if s != r[3] {
		failures = append(failures, fmt.Sprintf("route O: got %q oracle %q", s, r[3]))
	}
	if r[4] != "-" {
		rep.xRows++
		if s != r[4] && !strings.HasPrefix(s, r[4]+",") {
			failures = append(failures, "route X")
		}
	}
	return failures
}

// replay collects all failures in one Errorf beginning "failed rows", fails on
// missing functions, and returns row/error/X counts and worst O error in bound units.
// Float rows take precedence; otherwise exact O/X text checks apply.
func replay[T Float](t replayTester, function string, f func([]T, string) (out[T], error)) report {
	checkDecoders()
	file := fileOf[T]()
	all := rows[T]()
	selected := make([][]string, 0, len(all))
	for _, r := range all {
		if r[0] == function {
			selected = append(selected, r)
		}
	}
	exact := len(selected) == 0
	if exact {
		file = "exact.tsv"
		for _, r := range exactRows() {
			if r[0] == function {
				selected = append(selected, r)
			}
		}
	}
	rep := report{}
	failures := make([]string, 0)
	last := map[string][2]float64{}
	for _, r := range selected {
		rep.rows++
		a := []T{}
		if !exact {
			v, e := fixture.Floats(r[1], ",")
			if e != nil {
				panic(e)
			}
			a = make([]T, len(v))
			for i, x := range v {
				a[i] = T(x)
			}
		}
		got, e := f(a, r[1])
		checks := []string{}
		switch {
		case r[2] != "-":
			rep.errorRows++
			if !errorMatches(r[2], e) {
				checks = append(checks, fmt.Sprintf("expected %s got %v", r[2], e))
			}
		case e != nil || got.exact != exact:
			checks = append(checks, fmt.Sprintf("wrong kind of result: %+v %v", got, e))
		case exact:
			checks = exactChecks(r, got.text, &rep)
		default:
			checks = floatChecks[T](r, float64(got.value), &rep, last)
		}
		for _, c := range checks {
			failures = append(failures, fmt.Sprintf("%s %s(%s): %s", file, function, r[1], c))
		}
	}
	if rep.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	return rep
}

func shape2[T Float](f func(T, T) (T, error)) func([]T, string) (out[T], error) {
	return func(a []T, _ string) (out[T], error) { v, e := f(a[0], a[1]); return out[T]{value: v}, e }
}

func shape3[T Float](f func(T, T, T) (T, error)) func([]T, string) (out[T], error) {
	return func(a []T, _ string) (out[T], error) { v, e := f(a[0], a[1], a[2]); return out[T]{value: v}, e }
}

func shape4[T Float](f func(T, T, T, T) (T, error)) func([]T, string) (out[T], error) {
	return func(a []T, _ string) (out[T], error) { v, e := f(a[0], a[1], a[2], a[3]); return out[T]{value: v}, e }
}

func shape5[T Float](f func(T, T, T, T, T) (T, error)) func([]T, string) (out[T], error) {
	return func(a []T, _ string) (out[T], error) {
		v, e := f(a[0], a[1], a[2], a[3], a[4])
		return out[T]{value: v}, e
	}
}

func shape6[T Float](f func(T, T, T, T, T, T) (T, error)) func([]T, string) (out[T], error) {
	return func(a []T, _ string) (out[T], error) {
		v, e := f(a[0], a[1], a[2], a[3], a[4], a[5])
		return out[T]{value: v}, e
	}
}
