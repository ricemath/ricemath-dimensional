package dimensional

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dimensional-rust/go/internal/fixture"
)

func piRows(n int) [][]Rational {
	out := make([][]Rational, n)
	for i := range out {
		out[i] = make([]Rational, MaxVariables)
	}
	return out
}

func piExact(function, args string) (any, error) {
	vars, rest := variables(args)
	indices := func(a []int64) []int { return mapped(a, func(v int64) int { return int(v) }) }
	out := make([]int, int(rest[len(rest)-1]))
	n, err := 0, error(nil)
	switch function {
	case "default_repeating":
		n, err = DefaultRepeating(vars, out)
	case "repeating_by_preference":
		n, err = RepeatingByPreference(vars, indices(rest[:len(rest)-1]), out)
	case "is_repeating_set":
		ok, e := IsRepeatingSet(vars, indices(rest[1:]))
		return map[bool]string{true: "1", false: "0"}[ok], e
	case "pi_groups":
		groups := piRows(len(out))
		n, err = PiGroups(vars, indices(rest[1:1+rest[0]]), groups)
		text := []string{join([]int{n})}
		for _, row := range groups[:n] {
			text = append(text, join(row[:len(vars)]))
		}
		return strings.Join(text, ","), err
	}
	return join(append([]int{n}, out[:n]...)), err
}

// Given oracle rows, when selecting sets and groups, then both exact routes agree.
func TestDefaultRepeatingPiGroupsRepeatingByPreferenceIsRepeatingSetReplays(t *testing.T) {
	for _, name := range []string{"default_repeating", "pi_groups"} {
		rep := replay[float64](t, name, func(_ []float64, s string) (any, error) { return piExact(name, s) })
		t.Logf("%s: %+v", name, rep)
	}
	table := must(fixture.Read("../tests/data/repeating.tsv"))
	failIf(t, len(table.Rows) != 47, len(table.Rows))
	for _, row := range table.Rows {
		got, err := piExact(row[0], row[1])
		if row[2] == "-" {
			failIf(t, err != nil || got != row[3] || got != row[4], row)
		} else {
			failIf(t, !errorMatches(row[2], err), row)
		}
	}
	t.Logf("repeating: %d rows", len(table.Rows))
}

func piSimilarity[T Float](t *testing.T, file string) {
	table := must(fixture.Read("../tests/data/" + file))
	rep := report{rows: len(table.Rows)}
	counts := map[string]int{}
	for _, row := range table.Rows {
		a := strings.Split(row[1], ",")
		n := int(number(a[0]))
		group := mapped(a[1:1+n], func(s string) Rational { return must(NewRational(int64(number(s)), 2)) })
		values := mapped(a[1+n:], func(s string) T { return T(number(s)) })
		var y T
		var err error
		counts[row[0]]++
		if row[0] == "pi_value" {
			y, err = PiValue(group, values)
		} else {
			y, err = PrototypeValue(group, values[:n], values[n:2*n], int(values[2*n]))
		}
		if row[2] != "-" {
			rep.errorRows++
			failIf(t, !errorMatches(row[2], err), row)
		} else {
			failIf(t, err != nil, err)
			floatChecks[T](row, float64(y), &rep, map[string][2]float64{}, func(ok bool, message string) {
				if !ok {
					t.Errorf("%s %v: %s", file, row, message)
				}
			})
		}
	}
	failIf(t, counts["pi_value"] != 15 || counts["prototype_value"] != 15, counts)
	t.Logf("%s: %+v", file, rep)
}

func TestPiValuePrototypeValueGeneratedRoutes(t *testing.T) {
	piSimilarity[float64](t, "similarity.tsv")
	piSimilarity[float32](t, "similarity_f32.tsv")
}

// Given invalid inputs, when checking them, then the first Rust rule determines the argument name.
func TestDefaultRepeatingPiValuePrototypeValueValidationOrder(t *testing.T) {
	for _, tc := range []struct {
		vars []Dimension
		name string
	}{
		{nil, "vars"}, {make([]Dimension, 17), "vars"}, {[]Dimension{NewDimension(0, 17, 0, 0, 0, 0, 0)}, "vars"}, {[]Dimension{NewDimension(0, 1, 0, 0, 0, 0, 0)}, "out"},
	} {
		_, err := DefaultRepeating(tc.vars, nil)
		var invalid *InvalidInputError
		failIf(t, !errors.As(err, &invalid), err)
		failIf(t, invalid.Name != tc.name, invalid)
	}
	for _, exponent := range []Rational{must(NewRational(1, 3)), RationalFromInt(math.MinInt64), RationalFromInt(math.MaxInt64)} {
		_, err := PiValue([]Rational{exponent}, []float64{math.NaN()})
		failIf(t, !errorMatches("InvalidInput:group", err), err)
	}
	for _, value := range []float64{0, -1, math.Inf(1), math.Inf(-1), math.NaN()} {
		_, err := PiValue([]Rational{RationalFromInt(0)}, []float64{value})
		failIf(t, !errorMatches("InvalidInput:values", err), err)
	}
	for _, tc := range []struct {
		model, prototype []float64
		unknown          int
		name             string
	}{
		{nil, nil, 5, "model"}, {[]float64{1}, nil, 5, "prototype"}, {[]float64{1}, []float64{1}, 1, "unknown"},
	} {
		_, err := PrototypeValue([]Rational{RationalFromInt(1)}, tc.model, tc.prototype, tc.unknown)
		failIf(t, !errorMatches("InvalidInput:"+tc.name, err), err)
	}
}

func TestPiGroupsLengthHasHalfExponentOnArea(t *testing.T) {
	vars := []Dimension{NewDimension(0, 2, 0, 0, 0, 0, 0), NewDimension(0, 1, 0, 0, 0, 0, 0), NewDimension(0, 0, 1, 0, 0, 0, 0)}
	out := piRows(1)
	failIf(t, must(PiGroups(vars, []int{0, 2}, out)) != 1, out)
	failIf(t, out[0][0] != must(NewRational(-1, 2)) || out[0][1] != RationalFromInt(1) || !out[0][2].IsZero(), out)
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
}
