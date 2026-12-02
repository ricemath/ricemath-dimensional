package dimensional

import "slices"

// DefaultRepeating writes the first r independent column indices, r=rank(vars).
// Indices are unitless. ErrInvalidInput checks vars, then out capacity; later slots stay intact.
func DefaultRepeating(vars []Dimension, out []int) (int, error) {
	form, err := NewEchelon(vars)
	if err != nil {
		return 0, err
	}
	if len(out) < form.Rank() {
		return 0, &InvalidInputError{Name: "out", Reason: "must hold rank indices"}
	}
	copy(out, form.Pivots())
	return form.Rank(), nil
}

// RepeatingByPreference writes r independent indices in order, r=rank(vars).
// Indices are unitless. ErrInvalidInput checks vars, then order permutation, then out capacity.
func RepeatingByPreference(vars []Dimension, order []int, out []int) (int, error) {
	if err := checkVariables(vars); err != nil {
		return 0, err
	}
	if len(order) != len(vars) {
		return 0, &InvalidInputError{Name: "order", Reason: "must be a permutation of the variable indices"}
	}
	if err := checkPiIndices(vars, order, "order"); err != nil {
		return 0, err
	}
	columns := make([]Dimension, len(vars))
	for i, index := range order {
		columns[i] = vars[index]
	}
	form, err := NewEchelon(columns)
	if err != nil {
		return 0, err
	}
	if len(out) < form.Rank() {
		return 0, &InvalidInputError{Name: "out", Reason: "must hold rank indices"}
	}
	for i, pivot := range form.Pivots() {
		out[i] = order[pivot]
	}
	return form.Rank(), nil
}

// IsRepeatingSet tests len(repeating)=rank(vars)=rank(repeating columns).
// The result is unitless. ErrInvalidInput checks vars then duplicate or invalid repeating indices.
// A dependent set or wrong count returns false; an empty set spans rank zero.
func IsRepeatingSet(vars []Dimension, repeating []int) (bool, error) {
	if err := checkVariables(vars); err != nil {
		return false, err
	}
	if err := checkPiIndices(vars, repeating, "repeating"); err != nil {
		return false, err
	}
	rank, err := Rank(vars)
	if err != nil {
		return false, err
	}
	if len(repeating) != rank {
		return false, nil
	}
	selected, err := piRepeatingRank(vars, repeating)
	return selected == rank, err
}

func checkPiIndices(vars []Dimension, indices []int, name string) error {
	var seen [MaxVariables]bool
	for _, i := range indices {
		if i < 0 || i >= len(vars) {
			return &InvalidInputError{Name: name, Reason: "an index is not less than the number of variables"}
		}
		if seen[i] {
			return &InvalidInputError{Name: name, Reason: "an index is twice in it"}
		}
		seen[i] = true
	}
	return nil
}

func piRepeatingRank(vars []Dimension, repeating []int) (int, error) {
	if len(repeating) == 0 {
		return 0, nil
	}
	columns := make([]Dimension, len(repeating))
	for i, index := range repeating {
		columns[i] = vars[index]
	}
	return Rank(columns)
}

func checkPiRepeating(vars []Dimension, repeating []int, rank int) error {
	if err := checkPiIndices(vars, repeating, "repeating"); err != nil {
		return err
	}
	if len(repeating) != rank {
		return &InvalidInputError{Name: "repeating", Reason: "must hold rank indices"}
	}
	selected, err := piRepeatingRank(vars, repeating)
	if err != nil {
		return err
	}
	if selected != rank {
		return &InvalidInputError{Name: "repeating", Reason: "the repeating variables are not independent"}
	}
	return nil
}

// PiGroups writes k=n-rank dimensionless products: q*prod(repeating[j]^a[j]),
// where sum(a[j]*vars[repeating[j]])=-vars[q]. Groups follow free column order.
// ErrInvalidInput checks vars, repeating range/duplicates/count/independence, then out.
// Used rows need 16 entries; their first 16 entries are replaced, later rows stay intact.
// Exact arithmetic overflow gives ErrNoValue. Exponents have no units.
func PiGroups(vars []Dimension, repeating []int, out [][]Rational) (int, error) {
	form, err := NewEchelon(vars)
	if err != nil {
		return 0, err
	}
	rank := form.Rank()
	if err = checkPiRepeating(vars, repeating, rank); err != nil {
		return 0, err
	}
	count := len(vars) - rank
	if len(out) < count {
		return 0, &InvalidInputError{Name: "out", Reason: "must hold n - rank groups"}
	}
	for _, row := range out[:count] {
		if len(row) < MaxVariables {
			return 0, &InvalidInputError{Name: "out", Reason: "each group must hold 16 entries"}
		}
	}
	origin := slices.Clone(repeating)
	for i := range vars {
		if !slices.Contains(repeating, i) {
			origin = append(origin, i)
		}
	}
	columns := make([]Dimension, len(vars))
	for i, index := range origin {
		columns[i] = vars[index]
	}
	form, err = NewEchelon(columns)
	if err != nil {
		return 0, err
	}
	for g, variable := range origin[rank:] {
		for i := range MaxVariables {
			out[g][i] = RationalFromInt(0)
		}
		for j, index := range repeating {
			out[g][index], err = form.Entry(j, rank+g).CheckedNeg()
			if err != nil {
				return 0, err
			}
		}
		out[g][variable] = RationalFromInt(1)
	}
	return count, nil
}

// PiValue evaluates the dimensionless product prod(values[j]^group[j]) with scaled arithmetic.
// ErrInvalidInput checks group (1..16 half-integers within +/-16), then equally sized,
// positive finite values. Result overflow gives ErrNoValue; values must use consistent units.
func PiValue[T Float](group []Rational, values []T) (T, error) {
	powers, err := piHalfPowers(group)
	if err != nil {
		return 0, err
	}
	if err = checkPiValues(values, len(group), "values"); err != nil {
		return 0, err
	}
	return evaluatePi(powers, values, nil, -1, 0)
}

// PrototypeValue solves prod(prototype[j]^group[j])=prod(model[j]^group[j]) for unknown.
// The result has the unknown quantity's units; model and prototype must use consistent units.
// ErrInvalidInput checks group as PiValue, model then prototype (equal length, positive
// finite), then unknown (an index with exponent +/-1). The placeholder is checked but unused.
// Result overflow gives ErrNoValue.
func PrototypeValue[T Float](group []Rational, model []T, prototype []T, unknown int) (T, error) {
	powers, err := piHalfPowers(group)
	if err != nil {
		return 0, err
	}
	if err = checkPiValues(model, len(group), "model"); err != nil {
		return 0, err
	}
	if err = checkPiValues(prototype, len(group), "prototype"); err != nil {
		return 0, err
	}
	if unknown < 0 || unknown >= len(group) || (powers[unknown] != 2 && powers[unknown] != -2) {
		return 0, &InvalidInputError{Name: "unknown", Reason: "must index an exponent of 1 or -1"}
	}
	return evaluatePi(powers, model, prototype, unknown, powers[unknown]/2)
}

func piHalfPowers(group []Rational) ([]int64, error) {
	if len(group) == 0 || len(group) > MaxVariables {
		return nil, &InvalidInputError{Name: "group", Reason: "must hold 1 to 16 exponents"}
	}
	powers := make([]int64, len(group))
	for i, a := range group {
		if a.Denom() < 1 || a.Denom() > 2 || a.Numer() < -MaxExponent*a.Denom() || a.Numer() > MaxExponent*a.Denom() {
			return nil, &InvalidInputError{Name: "group", Reason: "requires half-integers within +/-16"}
		}
		powers[i] = a.Numer() * (2 / a.Denom())
	}
	return powers, nil
}

func checkPiValues[T Float](values []T, n int, name string) error {
	if len(values) != n {
		return &InvalidInputError{Name: name, Reason: "must have the same length as group"}
	}
	for _, value := range values {
		if _, err := check(name, value, positive); err != nil {
			return err
		}
	}
	return nil
}

func evaluatePi[T Float](powers []int64, model, prototype []T, unknown int, sign int64) (T, error) {
	const capacity = 2 + 2*16*32
	num, den := make([]T, 0, capacity), make([]T, 0, capacity)
	for j, h := range powers {
		c := h
		if unknown >= 0 {
			c = h * sign
			if j == unknown {
				c = 2
			}
		}
		magnitude := c
		if magnitude < 0 {
			magnitude = -magnitude
		}
		for range magnitude {
			if c > 0 {
				num = append(num, model[j])
			} else {
				den = append(den, model[j])
			}
			if unknown >= 0 && j != unknown {
				if c > 0 {
					den = append(den, prototype[j])
				} else {
					num = append(num, prototype[j])
				}
			}
		}
	}
	return sqrtRatio(num, den)
}
