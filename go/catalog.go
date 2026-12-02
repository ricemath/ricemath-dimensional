package dimensional

// Factor describes name^(Exponent/Denominator); Dimension gives its coherent units.
// It is metadata and performs no validation or fallible operation.
type Factor struct {
	Name      string
	Dimension Dimension
	Exponent  int32
}

// Number defines a dimensionless product of Factors raised to Exponent/Denominator.
// Its text and integer powers carry no units and cannot fail.
type Number struct {
	Symbol, Name, Function, Definition string
	Denominator                        int32
	Factors                            []Factor
}

var numbers = []Number{
	{"Re", "Reynolds number", "reynolds", "rho v l / mu", 1, []Factor{{"rho", NewDimension(1, -3, 0, 0, 0, 0, 0), 1}, {"v", NewDimension(0, 1, -1, 0, 0, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"mu", NewDimension(1, -1, -1, 0, 0, 0, 0), -1}}},
	{"Ma", "Mach number", "mach", "v / c", 1, []Factor{{"v", NewDimension(0, 1, -1, 0, 0, 0, 0), 1}, {"c", NewDimension(0, 1, -1, 0, 0, 0, 0), -1}}},
	{"Fr", "Froude number", "froude", "v / sqrt(g l)", 2, []Factor{{"v", NewDimension(0, 1, -1, 0, 0, 0, 0), 2}, {"g", NewDimension(0, 1, -2, 0, 0, 0, 0), -1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), -1}}},
	{"Eu", "Euler number", "euler", "dp / (rho v^2)", 1, []Factor{{"dp", NewDimension(1, -1, -2, 0, 0, 0, 0), 1}, {"rho", NewDimension(1, -3, 0, 0, 0, 0, 0), -1}, {"v", NewDimension(0, 1, -1, 0, 0, 0, 0), -2}}},
	{"Sr", "Strouhal number", "strouhal", "f l / v", 1, []Factor{{"f", NewDimension(0, 0, -1, 0, 0, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"v", NewDimension(0, 1, -1, 0, 0, 0, 0), -1}}},
	{"Kn", "Knudsen number", "knudsen", "lambda / l", 1, []Factor{{"lambda", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), -1}}},
	{"We", "Weber number", "weber", "rho v^2 l / sigma", 1, []Factor{{"rho", NewDimension(1, -3, 0, 0, 0, 0, 0), 1}, {"v", NewDimension(0, 1, -1, 0, 0, 0, 0), 2}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"sigma", NewDimension(1, 0, -2, 0, 0, 0, 0), -1}}},
	{"Ca", "capillary number", "capillary", "mu v / sigma", 1, []Factor{{"mu", NewDimension(1, -1, -1, 0, 0, 0, 0), 1}, {"v", NewDimension(0, 1, -1, 0, 0, 0, 0), 1}, {"sigma", NewDimension(1, 0, -2, 0, 0, 0, 0), -1}}},
	{"Bo", "Bond number", "bond", "drho g l^2 / sigma", 1, []Factor{{"drho", NewDimension(1, -3, 0, 0, 0, 0, 0), 1}, {"g", NewDimension(0, 1, -2, 0, 0, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 2}, {"sigma", NewDimension(1, 0, -2, 0, 0, 0, 0), -1}}},
	{"Sc", "Schmidt number", "schmidt", "nu / d", 1, []Factor{{"nu", NewDimension(0, 2, -1, 0, 0, 0, 0), 1}, {"d", NewDimension(0, 2, -1, 0, 0, 0, 0), -1}}},
	{"Sh", "Sherwood number", "sherwood", "hm l / d", 1, []Factor{{"hm", NewDimension(0, 1, -1, 0, 0, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"d", NewDimension(0, 2, -1, 0, 0, 0, 0), -1}}},
	{"Le", "Lewis number", "lewis", "alpha / d", 1, []Factor{{"alpha", NewDimension(0, 2, -1, 0, 0, 0, 0), 1}, {"d", NewDimension(0, 2, -1, 0, 0, 0, 0), -1}}},
	{"Pe_m", "mass transfer Peclet number", "mass_peclet", "v l / d", 1, []Factor{{"v", NewDimension(0, 1, -1, 0, 0, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"d", NewDimension(0, 2, -1, 0, 0, 0, 0), -1}}},
	{"Pr", "Prandtl number", "prandtl", "cp mu / k", 1, []Factor{{"cp", NewDimension(0, 2, -2, 0, -1, 0, 0), 1}, {"mu", NewDimension(1, -1, -1, 0, 0, 0, 0), 1}, {"k", NewDimension(1, 1, -3, 0, -1, 0, 0), -1}}},
	{"Nu", "Nusselt number", "nusselt", "h l / k", 1, []Factor{{"h", NewDimension(1, 0, -3, 0, -1, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"k", NewDimension(1, 1, -3, 0, -1, 0, 0), -1}}},
	{"Bi", "Biot number", "biot", "h l / k", 1, []Factor{{"h", NewDimension(1, 0, -3, 0, -1, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"k", NewDimension(1, 1, -3, 0, -1, 0, 0), -1}}},
	{"Pe", "heat transfer Peclet number", "peclet", "v l / alpha", 1, []Factor{{"v", NewDimension(0, 1, -1, 0, 0, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"alpha", NewDimension(0, 2, -1, 0, 0, 0, 0), -1}}},
	{"St", "Stanton number", "stanton", "h / (rho v cp)", 1, []Factor{{"h", NewDimension(1, 0, -3, 0, -1, 0, 0), 1}, {"rho", NewDimension(1, -3, 0, 0, 0, 0, 0), -1}, {"v", NewDimension(0, 1, -1, 0, 0, 0, 0), -1}, {"cp", NewDimension(0, 2, -2, 0, -1, 0, 0), -1}}},
	{"Fo", "Fourier number", "fourier", "alpha t / l^2", 1, []Factor{{"alpha", NewDimension(0, 2, -1, 0, 0, 0, 0), 1}, {"t", NewDimension(0, 0, 1, 0, 0, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), -2}}},
	{"Gr", "Grashof number", "grashof", "g beta dt l^3 / nu^2", 1, []Factor{{"g", NewDimension(0, 1, -2, 0, 0, 0, 0), 1}, {"beta", NewDimension(0, 0, 0, 0, -1, 0, 0), 1}, {"dt", NewDimension(0, 0, 0, 0, 1, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 3}, {"nu", NewDimension(0, 2, -1, 0, 0, 0, 0), -2}}},
	{"Ra", "Rayleigh number", "rayleigh", "g beta dt l^3 / (nu alpha)", 1, []Factor{{"g", NewDimension(0, 1, -2, 0, 0, 0, 0), 1}, {"beta", NewDimension(0, 0, 0, 0, -1, 0, 0), 1}, {"dt", NewDimension(0, 0, 0, 0, 1, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 3}, {"nu", NewDimension(0, 2, -1, 0, 0, 0, 0), -1}, {"alpha", NewDimension(0, 2, -1, 0, 0, 0, 0), -1}}},
	{"Ri", "Richardson number", "richardson", "g beta dt l / v^2", 1, []Factor{{"g", NewDimension(0, 1, -2, 0, 0, 0, 0), 1}, {"beta", NewDimension(0, 0, 0, 0, -1, 0, 0), 1}, {"dt", NewDimension(0, 0, 0, 0, 1, 0, 0), 1}, {"l", NewDimension(0, 1, 0, 0, 0, 0, 0), 1}, {"v", NewDimension(0, 1, -1, 0, 0, 0, 0), -2}}},
	{"Ec", "Eckert number", "eckert", "v^2 / (cp dt)", 1, []Factor{{"v", NewDimension(0, 1, -1, 0, 0, 0, 0), 2}, {"cp", NewDimension(0, 2, -2, 0, -1, 0, 0), -1}, {"dt", NewDimension(0, 0, 0, 0, 1, 0, 0), -1}}},
}

// Catalog returns the fixed definitions of prod(name^(Exponent/Denominator)).
// All 23 results are dimensionless; no inputs or errors. Treat the shared slice as read-only.
func Catalog() []Number { return numbers }

// Find returns the dimensionless product definition for an exact symbol (case and spaces count).
// ErrInvalidInput names symbol when unknown; no numerical units apply. Treat the shared result as read-only.
func Find(symbol string) (*Number, error) {
	for i := range numbers {
		if numbers[i].Symbol == symbol {
			return &numbers[i], nil
		}
	}
	return nil, &InvalidInputError{Name: "symbol", Reason: "must be a known catalog symbol"}
}
