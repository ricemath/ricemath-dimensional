package dimensional

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// smoothCase pairs the plain, U and Propagate forms of one in-scope function.
type smoothCase struct {
	name  string
	p     product
	plain func(v []float64) (float64, error)
	u     func(m []Measured[float64]) Result[float64]
	prop  func(v, s []float64, c [][]float64) Result[float64]
}

var smoothCases = []smoothCase{
	{
		"flow::reynolds", reynoldsProduct, func(v []float64) (float64, error) { return Reynolds(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return ReynoldsU(m[0], m[1], m[2], m[3]) }, ReynoldsPropagate[float64],
	},
	{
		"flow::reynolds_kinematic", reynoldsKinematicProduct, func(v []float64) (float64, error) { return ReynoldsKinematic(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return ReynoldsKinematicU(m[0], m[1], m[2]) }, ReynoldsKinematicPropagate[float64],
	},
	{
		"flow::mach", machProduct, func(v []float64) (float64, error) { return Mach(v[0], v[1]) },
		func(m []Measured[float64]) Result[float64] { return MachU(m[0], m[1]) }, MachPropagate[float64],
	},
	{
		"flow::froude", froudeProduct, func(v []float64) (float64, error) { return Froude(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return FroudeU(m[0], m[1], m[2]) }, FroudePropagate[float64],
	},
	{
		"flow::euler", eulerProduct, func(v []float64) (float64, error) { return Euler(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return EulerU(m[0], m[1], m[2]) }, EulerPropagate[float64],
	},
	{
		"convection::grashof", grashofProduct, func(v []float64) (float64, error) { return Grashof(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) Result[float64] { return GrashofU(m[0], m[1], m[2], m[3], m[4]) }, GrashofPropagate[float64],
	},
	{
		"convection::rayleigh", rayleighProduct, func(v []float64) (float64, error) { return Rayleigh(v[0], v[1], v[2], v[3], v[4], v[5]) },
		func(m []Measured[float64]) Result[float64] { return RayleighU(m[0], m[1], m[2], m[3], m[4], m[5]) }, RayleighPropagate[float64],
	},
	{
		"convection::richardson", richardsonProduct, func(v []float64) (float64, error) { return Richardson(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) Result[float64] { return RichardsonU(m[0], m[1], m[2], m[3], m[4]) }, RichardsonPropagate[float64],
	},
	{
		"heat::biot", biotProduct, func(v []float64) (float64, error) { return Biot(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return BiotU(m[0], m[1], m[2]) }, BiotPropagate[float64],
	},
	{
		"heat::boiling", boilingProduct, func(v []float64) (float64, error) { return Boiling(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return BoilingU(m[0], m[1], m[2]) }, BoilingPropagate[float64],
	},
	{
		"heat::fourier", fourierProduct, func(v []float64) (float64, error) { return Fourier(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return FourierU(m[0], m[1], m[2]) }, FourierPropagate[float64],
	},
	{
		"heat::graetz", graetzProduct, func(v []float64) (float64, error) { return Graetz(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return GraetzU(m[0], m[1], m[2], m[3]) }, GraetzPropagate[float64],
	},
	{
		"heat::jakob", jakobProduct, func(v []float64) (float64, error) { return Jakob(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return JakobU(m[0], m[1], m[2]) }, JakobPropagate[float64],
	},
	{
		"heat::nusselt", nusseltProduct, func(v []float64) (float64, error) { return Nusselt(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return NusseltU(m[0], m[1], m[2]) }, NusseltPropagate[float64],
	},
	{
		"heat::peclet", pecletProduct, func(v []float64) (float64, error) { return Peclet(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return PecletU(m[0], m[1], m[2]) }, PecletPropagate[float64],
	},
	{
		"heat::prandtl", prandtlProduct, func(v []float64) (float64, error) { return Prandtl(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return PrandtlU(m[0], m[1], m[2]) }, PrandtlPropagate[float64],
	},
	{
		"heat::stanton", stantonProduct, func(v []float64) (float64, error) { return Stanton(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return StantonU(m[0], m[1], m[2], m[3]) }, StantonPropagate[float64],
	},
	{
		"heat::stefan", stefanProduct, func(v []float64) (float64, error) { return Stefan(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return StefanU(m[0], m[1], m[2]) }, StefanPropagate[float64],
	},
	{
		"forces::archimedes", archimedesProduct, func(v []float64) (float64, error) { return Archimedes(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) Result[float64] { return ArchimedesU(m[0], m[1], m[2], m[3], m[4]) }, ArchimedesPropagate[float64],
	},
	{
		"forces::bond", bondProduct, func(v []float64) (float64, error) { return Bond(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return BondU(m[0], m[1], m[2], m[3]) }, BondPropagate[float64],
	},
	{
		"forces::capillary", capillaryProduct, func(v []float64) (float64, error) { return Capillary(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return CapillaryU(m[0], m[1], m[2]) }, CapillaryPropagate[float64],
	},
	{
		"forces::cauchy", cauchyProduct, func(v []float64) (float64, error) { return Cauchy(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return CauchyU(m[0], m[1], m[2]) }, CauchyPropagate[float64],
	},
	{
		"forces::dean", deanProduct, func(v []float64) (float64, error) { return Dean(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) Result[float64] { return DeanU(m[0], m[1], m[2], m[3], m[4]) }, DeanPropagate[float64],
	},
	{
		"forces::ekman", ekmanProduct, func(v []float64) (float64, error) { return Ekman(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return EkmanU(m[0], m[1], m[2]) }, EkmanPropagate[float64],
	},
	{
		"forces::galilei", galileiProduct, func(v []float64) (float64, error) { return Galilei(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return GalileiU(m[0], m[1], m[2]) }, GalileiPropagate[float64],
	},
	{
		"forces::knudsen", knudsenProduct, func(v []float64) (float64, error) { return Knudsen(v[0], v[1]) },
		func(m []Measured[float64]) Result[float64] { return KnudsenU(m[0], m[1]) }, KnudsenPropagate[float64],
	},
	{
		"forces::morton", mortonProduct, func(v []float64) (float64, error) { return Morton(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) Result[float64] { return MortonU(m[0], m[1], m[2], m[3], m[4]) }, MortonPropagate[float64],
	},
	{
		"forces::ohnesorge", ohnesorgeProduct, func(v []float64) (float64, error) { return Ohnesorge(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return OhnesorgeU(m[0], m[1], m[2], m[3]) }, OhnesorgePropagate[float64],
	},
	{
		"forces::rossby", rossbyProduct, func(v []float64) (float64, error) { return Rossby(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return RossbyU(m[0], m[1], m[2]) }, RossbyPropagate[float64],
	},
	{
		"forces::stokes_number", stokesNumberProduct, func(v []float64) (float64, error) { return StokesNumber(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return StokesNumberU(m[0], m[1], m[2]) }, StokesNumberPropagate[float64],
	},
	{
		"forces::strouhal", strouhalProduct, func(v []float64) (float64, error) { return Strouhal(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return StrouhalU(m[0], m[1], m[2]) }, StrouhalPropagate[float64],
	},
	{
		"forces::weber", weberProduct, func(v []float64) (float64, error) { return Weber(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return WeberU(m[0], m[1], m[2], m[3]) }, WeberPropagate[float64],
	},
	{
		"mass::damkohler", damkohlerProduct, func(v []float64) (float64, error) { return Damkohler(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return DamkohlerU(m[0], m[1], m[2]) }, DamkohlerPropagate[float64],
	},
	{
		"mass::lewis", lewisProduct, func(v []float64) (float64, error) { return Lewis(v[0], v[1]) },
		func(m []Measured[float64]) Result[float64] { return LewisU(m[0], m[1]) }, LewisPropagate[float64],
	},
	{
		"mass::mass_biot", massBiotProduct, func(v []float64) (float64, error) { return MassBiot(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return MassBiotU(m[0], m[1], m[2]) }, MassBiotPropagate[float64],
	},
	{
		"mass::mass_peclet", massPecletProduct, func(v []float64) (float64, error) { return MassPeclet(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return MassPecletU(m[0], m[1], m[2]) }, MassPecletPropagate[float64],
	},
	{
		"mass::mass_stanton", massStantonProduct, func(v []float64) (float64, error) { return MassStanton(v[0], v[1]) },
		func(m []Measured[float64]) Result[float64] { return MassStantonU(m[0], m[1]) }, MassStantonPropagate[float64],
	},
	{
		"mass::schmidt", schmidtProduct, func(v []float64) (float64, error) { return Schmidt(v[0], v[1]) },
		func(m []Measured[float64]) Result[float64] { return SchmidtU(m[0], m[1]) }, SchmidtPropagate[float64],
	},
	{
		"mass::sherwood", sherwoodProduct, func(v []float64) (float64, error) { return Sherwood(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return SherwoodU(m[0], m[1], m[2]) }, SherwoodPropagate[float64],
	},
	{
		"forces::archimedes", archimedesProduct, func(v []float64) (float64, error) { return Archimedes(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) Result[float64] { return ArchimedesU(m[0], m[1], m[2], m[3], m[4]) }, ArchimedesPropagate[float64],
	},
	{
		"forces::bond", bondProduct, func(v []float64) (float64, error) { return Bond(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return BondU(m[0], m[1], m[2], m[3]) }, BondPropagate[float64],
	},
	{
		"forces::capillary", capillaryProduct, func(v []float64) (float64, error) { return Capillary(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return CapillaryU(m[0], m[1], m[2]) }, CapillaryPropagate[float64],
	},
	{
		"forces::cauchy", cauchyProduct, func(v []float64) (float64, error) { return Cauchy(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return CauchyU(m[0], m[1], m[2]) }, CauchyPropagate[float64],
	},
	{
		"forces::dean", deanProduct, func(v []float64) (float64, error) { return Dean(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) Result[float64] { return DeanU(m[0], m[1], m[2], m[3], m[4]) }, DeanPropagate[float64],
	},
	{
		"forces::ekman", ekmanProduct, func(v []float64) (float64, error) { return Ekman(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return EkmanU(m[0], m[1], m[2]) }, EkmanPropagate[float64],
	},
	{
		"forces::galilei", galileiProduct, func(v []float64) (float64, error) { return Galilei(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return GalileiU(m[0], m[1], m[2]) }, GalileiPropagate[float64],
	},
	{
		"forces::knudsen", knudsenProduct, func(v []float64) (float64, error) { return Knudsen(v[0], v[1]) },
		func(m []Measured[float64]) Result[float64] { return KnudsenU(m[0], m[1]) }, KnudsenPropagate[float64],
	},
	{
		"forces::morton", mortonProduct, func(v []float64) (float64, error) { return Morton(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) Result[float64] { return MortonU(m[0], m[1], m[2], m[3], m[4]) }, MortonPropagate[float64],
	},
	{
		"forces::ohnesorge", ohnesorgeProduct, func(v []float64) (float64, error) { return Ohnesorge(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return OhnesorgeU(m[0], m[1], m[2], m[3]) }, OhnesorgePropagate[float64],
	},
	{
		"forces::rossby", rossbyProduct, func(v []float64) (float64, error) { return Rossby(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return RossbyU(m[0], m[1], m[2]) }, RossbyPropagate[float64],
	},
	{
		"forces::stokes_number", stokesNumberProduct, func(v []float64) (float64, error) { return StokesNumber(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return StokesNumberU(m[0], m[1], m[2]) }, StokesNumberPropagate[float64],
	},
	{
		"forces::strouhal", strouhalProduct, func(v []float64) (float64, error) { return Strouhal(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return StrouhalU(m[0], m[1], m[2]) }, StrouhalPropagate[float64],
	},
	{
		"forces::weber", weberProduct, func(v []float64) (float64, error) { return Weber(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return WeberU(m[0], m[1], m[2], m[3]) }, WeberPropagate[float64],
	},
	{
		"mass::damkohler", damkohlerProduct, func(v []float64) (float64, error) { return Damkohler(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return DamkohlerU(m[0], m[1], m[2]) }, DamkohlerPropagate[float64],
	},
	{
		"mass::lewis", lewisProduct, func(v []float64) (float64, error) { return Lewis(v[0], v[1]) },
		func(m []Measured[float64]) Result[float64] { return LewisU(m[0], m[1]) }, LewisPropagate[float64],
	},
	{
		"mass::mass_biot", massBiotProduct, func(v []float64) (float64, error) { return MassBiot(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return MassBiotU(m[0], m[1], m[2]) }, MassBiotPropagate[float64],
	},
	{
		"mass::mass_peclet", massPecletProduct, func(v []float64) (float64, error) { return MassPeclet(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return MassPecletU(m[0], m[1], m[2]) }, MassPecletPropagate[float64],
	},
	{
		"mass::mass_stanton", massStantonProduct, func(v []float64) (float64, error) { return MassStanton(v[0], v[1]) },
		func(m []Measured[float64]) Result[float64] { return MassStantonU(m[0], m[1]) }, MassStantonPropagate[float64],
	},
	{
		"mass::schmidt", schmidtProduct, func(v []float64) (float64, error) { return Schmidt(v[0], v[1]) },
		func(m []Measured[float64]) Result[float64] { return SchmidtU(m[0], m[1]) }, SchmidtPropagate[float64],
	},
	{
		"mass::sherwood", sherwoodProduct, func(v []float64) (float64, error) { return Sherwood(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return SherwoodU(m[0], m[1], m[2]) }, SherwoodPropagate[float64],
	},
	{
		"convection::eckert", eckertProduct, func(v []float64) (float64, error) { return Eckert(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return EckertU(m[0], m[1], m[2]) }, EckertPropagate[float64],
	},
	{
		"forces::hartmann", hartmannProduct, func(v []float64) (float64, error) { return Hartmann(v[0], v[1], v[2], v[3]) },
		func(m []Measured[float64]) Result[float64] { return HartmannU(m[0], m[1], m[2], m[3]) }, HartmannPropagate[float64],
	},
	{
		"mass::thiele_modulus", thieleModulusProduct, func(v []float64) (float64, error) { return ThieleModulus(v[0], v[1], v[2]) },
		func(m []Measured[float64]) Result[float64] { return ThieleModulusU(m[0], m[1], m[2]) }, ThieleModulusPropagate[float64],
	},
}

var smoothByName = func(name string) (smoothCase, bool) {
	for _, c := range smoothCases {
		if c.name == name {
			return c, true
		}
	}
	return smoothCase{}, false
}

var floats = func(t *testing.T, text string) []float64 {
	t.Helper()
	parts := strings.Split(text, ",")
	out := make([]float64, 0, len(parts))
	for _, s := range parts {
		v, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

var near = func(actual, want, tol float64) bool {
	return math.Abs(actual-want) <= tol*math.Max(math.Abs(want), 1e-300)
}

func TestSmoothMeasuredCallCompatibility(t *testing.T) {
	// Scenario: Measured call compatibility. Nominal bits equal the plain call, and the covered names are exact.
	seen := map[string]bool{}
	for _, c := range smoothCases {
		seen[c.name] = true
		n := len(c.p.names)
		v := make([]float64, n)
		exact := make([]Measured[float64], n)
		measured := make([]Measured[float64], n)
		sd := make([]float64, n)
		for i := range v {
			v[i], sd[i] = 1.25, 0.001
			exact[i], measured[i] = Exact(v[i]), Measured[float64]{v[i], 0.001}
		}
		want, err := c.plain(v)
		if err != nil {
			t.Fatal(c.name, err)
		}
		for _, r := range []Result[float64]{c.u(exact), c.u(measured), c.prop(v, sd, nil)} {
			if r.Err != nil || math.Float64bits(r.Value) != math.Float64bits(want) {
				t.Fatalf("%s: %+v want %v", c.name, r, want)
			}
		}
		if c.u(exact).StdDev != 0 || len(c.prop(v, make([]float64, n), nil).Gradient) != n {
			t.Fatalf("%s: exact inputs", c.name)
		}
	}
	// The reference table names every function: each is covered here or listed as still to come.
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	rest := map[string]bool{}
	for _, line := range strings.Split(string(data), "\n") {
		if name, _, _ := strings.Cut(line, "\t"); name != "" && !strings.HasPrefix(name, "#") && !seen[name] {
			rest[name] = true
		}
	}
	if len(seen) != 42 || len(rest) != 0 {
		t.Fatalf("covered %d, omitted %v: every in-scope function must be covered", len(seen), rest)
	}
	// float32 keeps the plain bits and rounds the widened deviation once.
	m32 := Measured[float32]{1.25, 0.001}
	plain, plainErr := Rayleigh[float32](1.25, 1.25, 1.25, 1.25, 1.25, 1.25)
	if plainErr != nil {
		t.Fatal(plainErr)
	}
	r32 := RayleighU(m32, m32, m32, m32, m32, m32)
	wide := RayleighPropagate([]float64{1.25, 1.25, 1.25, 1.25, 1.25, 1.25}, []float64{float64(m32.StdDev), float64(m32.StdDev), float64(m32.StdDev), float64(m32.StdDev), float64(m32.StdDev), float64(m32.StdDev)}, nil)
	if math.Float32bits(r32.Value) != math.Float32bits(plain) || r32.StdDev != float32(wide.StdDev) {
		t.Fatalf("float32 %+v %+v", r32, wide)
	}
}

func TestSmoothReferenceReplay(t *testing.T) {
	// Scenario: Smooth function reference replay. The copy is byte-identical to its source in a clone.
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	t.Run("copy", func(t *testing.T) {
		if want := repoFile(t, "tests/data/uncertain_reference.tsv"); !bytes.Equal(want, data) {
			t.Fatal("testdata copy differs from tests/data/uncertain_reference.tsv")
		}
	})
	count := 0
	for _, line := range strings.Split(string(data), "\n") {
		f := strings.Split(line, "\t")
		c, ok := smoothByName(f[0])
		if !ok {
			continue
		}
		r, rErr := strconv.ParseFloat(f[3], 64)
		tol, tolErr := strconv.ParseFloat(f[6], 64)
		if rErr != nil || tolErr != nil {
			t.Fatalf("%s: bad number in reference row %q", f[0], line)
		}
		n := len(c.p.names)
		corr := make([][]float64, n)
		for i := range corr {
			corr[i] = make([]float64, n)
			for j := range corr[i] {
				corr[i][j] = r
			}
			corr[i][i] = 1
		}
		got := c.prop(floats(t, f[1]), floats(t, f[2]), corr)
		if got.Err != nil || !near(got.StdDev, floats(t, f[5])[0], tol) {
			t.Fatalf("%s: %+v", line[:40], got)
		}
		for i, want := range floats(t, f[4]) {
			if !near(got.Gradient[i], want, tol) {
				t.Fatalf("%s gradient %d: %v want %v", f[0], i, got.Gradient[i], want)
			}
		}
		count++
	}
	if count != 168 { // every reference row, none omitted
		t.Fatalf("replayed %d rows, want 168", count)
	}
}

// diagnosePole checks the excluded pole: a two-sigma interval that reaches it is unavailable, on either side.
var diagnosePole = func(t *testing.T, c smoothCase, i int, edited, sds []float64) {
	t.Helper()
	name := c.p.names[i]
	for _, x := range []float64{-0.001, 0.001} {
		edited[i] = x
		var un *UnavailableError
		if r := c.prop(edited, sds, nil); !errors.As(r.Err, &un) || un.Reason != name+": uncertainty crosses the excluded zero pole" {
			t.Fatalf("%s %s pole: %+v", c.name, name, r)
		}
	}
}

// diagnoseInput checks the bad deviation, free zero, near_limit and invalid cases of input i.
var diagnoseInput = func(t *testing.T, c smoothCase, i int, base []float64) {
	t.Helper()
	name := c.p.names[i]
	sds := make([]float64, len(base))
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		sds[i] = s
		var bs *BadStdDevError
		if r := c.prop(base, sds, nil); !errors.As(r.Err, &bs) || bs.Input != name {
			t.Fatalf("%s %s: %v", c.name, name, r.Err)
		}
	}
	sds[i] = 0.001
	edited := append([]float64(nil), base...)
	if c.p.limits[i] == 'F' {
		edited[i] = 0
		want, wantErr := c.plain(edited)
		if wantErr != nil {
			t.Fatal(wantErr)
		}
		r := c.prop(edited, sds, nil)
		if r.Err != nil || r.Warning != nil || r.Value != want || math.IsNaN(r.Gradient[i]) {
			t.Fatalf("%s %s free zero: %+v", c.name, name, r)
		}
		return
	}
	if c.p.limits[i] == 'Z' {
		diagnosePole(t, c, i, edited, sds)
		return
	}
	edited[i] = 0.001
	want, wantErr := c.plain(edited)
	if wantErr != nil {
		t.Fatal(wantErr)
	}
	if r := c.prop(edited, sds, nil); r.Err != nil || r.Warning == nil || r.Warning.Input != name || r.Warning.String() != "near_limit: "+name || r.Value != want {
		t.Fatalf("%s %s near_limit: %+v", c.name, name, r)
	}
	edited[i] = -1
	var in *InvalidInputError
	if r := c.prop(edited, sds, nil); !errors.As(r.Err, &in) || in.Name != name || !errors.Is(r.Err, ErrInvalidInput) {
		t.Fatalf("%s %s invalid: %v", c.name, name, r.Err)
	}
}

func TestSmoothDiagnostics(t *testing.T) {
	// Scenario: Smooth function diagnostics. Errors name the input and reason; near_limit keeps the result.
	for _, c := range smoothCases {
		n := len(c.p.names)
		base := make([]float64, n)
		for i := range base {
			base[i] = 1.25
		}
		for i := range c.p.names {
			diagnoseInput(t, c, i, base)
		}
		bad := make([][]float64, n)
		for i := range bad {
			bad[i] = make([]float64, n)
			bad[i][i] = 2
		}
		var bc *BadCorrelationError
		if r := c.prop(base, make([]float64, n), bad); !errors.As(r.Err, &bc) {
			t.Fatalf("%s correlation: %v", c.name, r.Err)
		}
		if r := c.prop(base[:n-1], base[:n-1], nil); r.Err == nil {
			t.Fatalf("%s: short slice accepted", c.name)
		}
	}
	// Perfect correlation of two like inputs cancels in a ratio; the opposite doubles it.
	for _, rho := range []float64{-1, 1} {
		r := MachPropagate([]float64{1, 1}, []float64{0.1, 0.1}, [][]float64{{1, rho}, {rho, 1}})
		if want := map[float64]float64{-1: 0.2, 1: 0}[rho]; r.Err != nil || !near(r.StdDev, want, 1e-12) && r.StdDev != want {
			t.Fatalf("rho %v: %+v", rho, r)
		}
	}
	if (&UnavailableError{Reason: "dt"}).Error() != "unavailable: dt" {
		t.Fatal("unavailable text")
	}
}

func TestSmoothPlainCompatibility(t *testing.T) {
	// Scenario: Plain Go compatibility. Plain errors pass through the U and Propagate forms unchanged.
	for _, c := range smoothCases {
		n := len(c.p.names)
		v := make([]float64, n)
		m := make([]Measured[float64], n)
		for i := range v {
			v[i], m[i] = -1, Exact(-1.0)
		}
		_, want := c.plain(v)
		if want == nil {
			t.Fatalf("%s: plain accepted -1", c.name)
		}
		if got := c.u(m).Err; got == nil || got.Error() != want.Error() {
			t.Fatalf("%s U error %v want %v", c.name, got, want)
		}
		if got := c.prop(v, make([]float64, n), nil).Err; got == nil || got.Error() != want.Error() {
			t.Fatalf("%s Propagate error %v want %v", c.name, got, want)
		}
	}
}
