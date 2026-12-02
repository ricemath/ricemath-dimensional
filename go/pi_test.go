package dimensional

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dimensional-rust/go/internal/fixture"
)

func piRows(n int, value Rational) [][]Rational {
	out := make([][]Rational, n)
	for i := range out {
		out[i] = make([]Rational, MaxVariables)
		for j := range out[i] {
			out[i][j] = value
		}
	}
	return out
}
func piIndices(a []int64) []int { return mapped(a, func(v int64) int { return int(v) }) }
func repeatingText(s string, preference bool) (any, error) {
	vars, rest := variables(s)
	out := make([]int, int(rest[0]))
	var n int
	var err error
	if preference {
		order := make([]int, len(vars))
		for i := range order {
			order[i] = i
		}
		n, err = RepeatingByPreference(vars, order, out)
	} else {
		n, err = DefaultRepeating(vars, out)
	}
	if err != nil {
		return nil, err
	}
	return join(append([]int{n}, out[:n]...)), nil
}

func groupsText(s string) (any, error) {
	vars, rest := variables(s)
	repeating := piIndices(rest[1 : 1+rest[0]])
	out := piRows(int(rest[len(rest)-1]), RationalFromInt(0))
	n, err := PiGroups(vars, repeating, out)
	if err != nil {
		return nil, err
	}
	text := []string{join([]int{n})}
	for _, row := range out[:n] {
		text = append(text, join(row[:len(vars)]))
	}
	return strings.Join(text, ","), nil
}

// Given exact oracle rows, when selecting sets and groups, then O and X agree.
func TestDefaultRepeatingPiGroupsReplays(t *testing.T) {
	for _, tc := range []struct {
		name   string
		call   func(string) (any, error)
		counts [3]int
	}{
		{"default_repeating", func(s string) (any, error) { return repeatingText(s, false) }, [3]int{44, 23, 21}},
		{"default_repeating", func(s string) (any, error) { return repeatingText(s, true) }, [3]int{44, 23, 21}},
		{"pi_groups", groupsText, [3]int{159, 88, 71}},
	} {
		rep := replay[float64](t, tc.name, func(_ []float64, s string) (any, error) { return tc.call(s) })
		failIf(t, [3]int{rep.rows, rep.errorRows, rep.xRows} != tc.counts, rep)
		t.Logf("%s: %+v", tc.name, rep)
	}
}

func checkPiGroup(t *testing.T, vars []Dimension, repeating []int, row []Rational, free int) {
	t.Helper()
	for i, exponent := range row {
		if i == free {
			failIf(t, exponent != RationalFromInt(1), row)
		} else if !slices.Contains(repeating, i) {
			failIf(t, !exponent.IsZero(), row)
		}
	}
	for base := range 7 {
		sum := RationalFromInt(0)
		for j, v := range vars {
			sum = must(sum.CheckedAdd(must(row[j].CheckedMul(RationalFromInt(int64(v.Exponents[base]))))))
		}
		failIf(t, !sum.IsZero(), row)
	}
}

// Given every valid exact row, when grouping, then dimensions cancel and caller tails survive.
func TestPiGroupsAreDimensionlessDefaultRepeatingIsAccepted(t *testing.T) {
	sentinel := RationalFromInt(-7)
	for _, r := range exactRows() {
		if r[2] != "-" || (r[0] != "pi_groups" && r[0] != "default_repeating") {
			continue
		}
		vars, rest := variables(r[1])
		indices := make([]int, len(vars))
		rank := must(DefaultRepeating(vars, indices))
		out := piRows(len(vars)+1, sentinel)
		failIf(t, must(PiGroups(vars, indices[:rank], out)) != len(vars)-rank, r)
		if r[0] != "pi_groups" {
			continue
		}
		repeating := piIndices(rest[1 : 1+rest[0]])
		out = piRows(len(vars)+1, sentinel)
		n := must(PiGroups(vars, repeating, out))
		for _, row := range out[n:] {
			for _, e := range row {
				failIf(t, e != sentinel, "tail")
			}
		}
		g := 0
		for i := range vars {
			if !slices.Contains(repeating, i) {
				checkPiGroup(t, vars, repeating, out[g], i)
				g++
			}
		}
		failIf(t, g != n, r)
	}
}

func TestPiGroupsLengthHasHalfExponentOnArea(t *testing.T) {
	vars := []Dimension{NewDimension(0, 2, 0, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(0, 0, 1, 0, 0, 0, 0)}
	out := piRows(1, RationalFromInt(0))
	failIf(t, must(PiGroups(vars, []int{0, 2}, out)) != 1, out)
	failIf(t, !slices.Equal(out[0][:3], []Rational{must(NewRational(-1, 2)), RationalFromInt(1), RationalFromInt(0)}), out)
}

func preferredText(t *testing.T, vars []Dimension, rest []int64) (string, error) {
	t.Helper()
	order := piIndices(rest[:len(rest)-1])
	out := make([]int, int(rest[len(rest)-1]))
	for i := range out {
		out[i] = -1
	}
	n, err := RepeatingByPreference(vars, order, out)
	if err != nil {
		return "", err
	}
	for _, v := range out[n:] {
		failIf(t, v != -1, "tail")
	}
	failIf(t, !must(IsRepeatingSet(vars, out[:n])), out)
	failIf(t, must(PiGroups(vars, out[:n], piRows(MaxVariables, RationalFromInt(0)))) != len(vars)-n, out)
	first := -1
	for _, i := range order {
		if !vars[i].IsDimensionless() {
			first = i
			break
		}
	}
	failIf(t, (n == 0 && first != -1) || (n > 0 && out[0] != first), out)
	identity := true
	for i, v := range order {
		identity = identity && i == v
	}
	if identity {
		expected := make([]int, MaxVariables)
		failIf(t, must(DefaultRepeating(vars, expected)) != n || !slices.Equal(expected[:n], out[:n]), out)
	}
	return join(append([]int{n}, out[:n]...)), nil
}

// Given preference fixtures, when selecting or validating, then exact routes and properties agree.
func TestRepeatingByPreferenceIsRepeatingSetReplaysAndProperties(t *testing.T) {
	table := must(fixture.Read("../tests/data/repeating.tsv"))
	failIf(t, strings.Join(table.Columns, "\t") != "function\targs\terror\tvalue\tx", table.Columns)
	counts := [2]int{}
	for _, r := range table.Rows {
		vars, rest := variables(r[1])
		var got string
		var err error
		if r[0] == "repeating_by_preference" {
			counts[0]++
			got, err = preferredText(t, vars, rest)
		} else {
			counts[1]++
			failIf(t, r[0] != "is_repeating_set" || int(rest[0]) != len(rest)-1, r)
			var ok bool
			ok, err = IsRepeatingSet(vars, piIndices(rest[1:]))
			got = "0"
			if ok {
				got = "1"
			}
		}
		if r[2] == "-" {
			failIf(t, err != nil || got != r[3] || got != r[4], r)
		} else {
			failIf(t, !errorMatches(r[2], err), r)
		}
	}
	failIf(t, len(table.Rows) != 47 || counts[0] < 20 || counts[1] < 20, counts)
	failIf(t, must(IsRepeatingSet([]Dimension{NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(0, 2, 0, 0, 0, 0, 0), NewDimension(0, 0, 1, 0, 0, 0, 0)}, []int{0, 1})), "dependent")
	t.Logf("repeating: %d rows; counts %v", len(table.Rows), counts)
}

func similarityResult[T Float](r []string) (T, error) {
	a := strings.Split(r[1], ",")
	n := int(number(a[0]))
	group := mapped(a[1:1+n], func(s string) Rational { return must(NewRational(int64(number(s)), 2)) })
	values := func(s []string) []T { return mapped(s, func(v string) T { return T(number(v)) }) }
	model := values(a[1+n : 1+2*n])
	if r[0] == "pi_value" {
		return PiValue(group, model)
	}
	return PrototypeValue(group, model, values(a[1+2*n:1+3*n]), int(number(a[len(a)-1])))
}

func similarityReplay[T Float](t *testing.T, file string) {
	t.Helper()
	table := must(fixture.Read("../tests/data/" + file))
	failIf(t, strings.Join(table.Columns, "\t") != "function\targs\terror\to\tscale\tk\tx\tmono\tgroup", table.Columns)
	rep := report{}
	counts := [2]int{}
	for _, r := range table.Rows {
		i := 0
		if r[0] != "pi_value" {
			i = 1
		}
		counts[i]++
		rep.rows++
		y, err := similarityResult[T](r)
		if r[2] != "-" {
			rep.errorRows++
			failIf(t, !errorMatches(r[2], err), r)
			continue
		}
		failIf(t, err != nil, err)
		floatChecks[T](r, float64(y), &rep, map[string][2]float64{}, func(ok bool, message string) {
			if !ok {
				t.Errorf("%s %v: %s", file, r, message)
			}
		})
	}
	failIf(t, counts != [2]int{15, 15}, counts)
	t.Logf("%s: %+v", file, rep)
}

func similarityProperties[T Float](t *testing.T) {
	t.Helper()
	a := []T{1.25, 2.5, 4, 0.5}
	r := RationalFromInt
	group := []Rational{r(1), r(1), r(1), r(-1)}
	closeTo := func(x, y T) { failIf(t, abs(T(x-y)) > T(64)*epsilon[T]()*abs(y), []T{x, y}) }
	closeTo(must(PiValue([]Rational{r(0), r(0), r(0), r(0)}, a)), T(1))
	closeTo(must(PiValue(group, a)), must(Reynolds(a[0], a[1], a[2], a[3])))
	for unknown := range 4 {
		p := []T{2, 2, 2, 2}
		p[unknown] = must(PrototypeValue(group, a, p, unknown))
		closeTo(must(PiValue(group, p)), must(PiValue(group, a)))
		closeTo(must(PrototypeValue(group, a, a, unknown)), a[unknown])
	}
}

func TestPiValuePrototypeValueGeneratedRoutesAndProperties(t *testing.T) {
	similarityReplay[float64](t, "similarity.tsv")
	similarityReplay[float32](t, "similarity_f32.tsv")
	similarityProperties[float64](t)
	similarityProperties[float32](t)
}

func TestPiValuePrototypeValueValidationOrderAndRationalLimits(t *testing.T) {
	r := RationalFromInt
	for _, exponent := range []Rational{must(NewRational(1, 3)), r(math.MinInt64), r(math.MaxInt64)} {
		_, err := PiValue([]Rational{exponent}, []float64{math.NaN()})
		failIf(t, !errorMatches("InvalidInput:group", err), err)
	}
	for _, tc := range []struct {
		model, prototype []float64
		unknown          int
		name             string
	}{
		{nil, nil, 5, "model"},
		{[]float64{1}, nil, 5, "prototype"},
		{[]float64{1}, []float64{1}, 1, "unknown"},
		{[]float64{1}, []float64{1}, -1, "unknown"},
	} {
		_, err := PrototypeValue([]Rational{r(1)}, tc.model, tc.prototype, tc.unknown)
		failIf(t, !errorMatches("InvalidInput:"+tc.name, err), err)
	}
	_, err := PiValue[float64]([]Rational{r(1)}, nil)
	failIf(t, !errorMatches("InvalidInput:values", err), err)
	for _, value := range []float64{0, -1, math.Inf(1), math.Inf(-1), math.NaN()} {
		_, err := PiValue([]Rational{r(0)}, []float64{value})
		failIf(t, !errorMatches("InvalidInput:values", err), err)
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	functions := map[string]any{
		"catalog": Catalog, "find": Find, "grashof": Grashof[float64], "rayleigh": Rayleigh[float64], "richardson": Richardson[float64], "eckert": Eckert[float64],
		"reynolds": Reynolds[float64], "reynolds_kinematic": ReynoldsKinematic[float64], "mach": Mach[float64], "froude": Froude[float64], "euler": Euler[float64],
		"strouhal": Strouhal[float64], "knudsen": Knudsen[float64], "weber": Weber[float64], "capillary": Capillary[float64], "bond": Bond[float64],
		"archimedes": Archimedes[float64], "galilei": Galilei[float64], "morton": Morton[float64], "ohnesorge": Ohnesorge[float64], "dean": Dean[float64], "rossby": Rossby[float64], "ekman": Ekman[float64], "cauchy": Cauchy[float64], "stokes_number": StokesNumber[float64], "hartmann": Hartmann[float64],
		"prandtl": Prandtl[float64], "nusselt": Nusselt[float64], "biot": Biot[float64], "peclet": Peclet[float64], "stanton": Stanton[float64], "fourier": Fourier[float64], "jakob": Jakob[float64], "stefan": Stefan[float64], "graetz": Graetz[float64], "boiling": Boiling[float64],
		"schmidt": Schmidt[float64], "sherwood": Sherwood[float64], "lewis": Lewis[float64], "mass_peclet": MassPeclet[float64], "damkohler": Damkohler[float64], "thiele_modulus": ThieleModulus[float64], "mass_stanton": MassStanton[float64], "mass_biot": MassBiot[float64],
		"rank": Rank, "product_dimension": ProductDimension, "nullspace_basis": NullspaceBasis, "format_dimension": FormatDimension, "parse_dimension": ParseDimension,
		"default_repeating": DefaultRepeating, "repeating_by_preference": RepeatingByPreference, "is_repeating_set": IsRepeatingSet, "pi_groups": PiGroups, "pi_value": PiValue[float64], "prototype_value": PrototypeValue[float64],
	}
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"catalog", "convection", "flow", "forces", "heat", "mass", "matrix", "notation", "nullspace", "pi"} {
		data := string(must(os.ReadFile(filepath.Clean("../src/" + module + ".rs"))))
		data, _, _ = strings.Cut(data, "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(data, -1) {
			names[match[1]] = true
		}
	}
	failIf(t, len(names) != 55 || len(functions) != len(names), len(names))
	for name := range names {
		f, ok := functions[name]
		failIf(t, !ok || reflect.TypeOf(f).Kind() != reflect.Func, name)
	}
	for name := range functions {
		failIf(t, !names[name], name)
	}
}

// Given invalid arguments, when validating, then the first Rust rule wins and outputs stay intact.
func TestDefaultRepeatingPiGroupsValidationOrder(t *testing.T) {
	length := NewDimension(0, 1, 0, 0, 0, 0, 0)
	vars := []Dimension{length, length}
	out := []int{91, 92}
	for _, tc := range []struct {
		vars         []Dimension
		out          []int
		name, reason string
	}{
		{nil, nil, "vars", "must hold 1 to 16 variables"},
		{make([]Dimension, MaxVariables+1), nil, "vars", "must hold 1 to 16 variables"},
		{[]Dimension{NewDimension(0, 17, 0, 0, 0, 0, 0)}, nil, "vars", "an exponent is larger than 16 in magnitude"},
		{vars, nil, "out", "must hold rank indices"},
	} {
		_, err := DefaultRepeating(tc.vars, tc.out)
		var invalid *InvalidInputError
		failIf(t, !errors.As(err, &invalid), err)
		failIf(t, invalid.Name != tc.name || invalid.Reason != tc.reason, invalid)
	}
	failIf(t, must(DefaultRepeating(vars, out)) != 1 || !slices.Equal(out, []int{0, 92}), out)
	for _, repeating := range [][]int{{-1}, {2}, {0, 0}, {}, {0, 1}} {
		_, err := PiGroups(vars, repeating, nil)
		failIf(t, !errorMatches("InvalidInput:repeating", err), err)
	}
	rows := piRows(2, RationalFromInt(91))
	rows[0] = rows[0][:MaxVariables-1]
	_, err := PiGroups(vars, []int{0}, rows)
	failIf(t, !errorMatches("InvalidInput:out", err), err)
	for _, row := range rows {
		for _, value := range row {
			failIf(t, value != RationalFromInt(91), rows)
		}
	}
	_, err = RepeatingByPreference(vars, []int{-1, 1}, out)
	failIf(t, !errorMatches("InvalidInput:order", err), err)
	_, err = IsRepeatingSet(vars, []int{-1})
	failIf(t, !errorMatches("InvalidInput:repeating", err), err)
}
