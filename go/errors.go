package dimensional

import "errors"

// ErrInvalidInput identifies an argument that violates an input rule.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies a valid input whose result cannot be represented.
var ErrNoValue = errors.New("no value")

// InvalidInputError describes the first invalid argument in signature order.
type InvalidInputError struct {
	Name, Reason string
}

func (e *InvalidInputError) Error() string {
	return "invalid input " + e.Name + ": " + e.Reason
}

// Is matches the invalid-input sentinel.
func (e *InvalidInputError) Is(target error) bool {
	return target == ErrInvalidInput
}

// NoValueError describes an unrepresentable result.
type NoValueError struct {
	Reason string
}

func (e *NoValueError) Error() string {
	return "no value: " + e.Reason
}

// Is matches the no-value sentinel.
func (e *NoValueError) Is(target error) bool {
	return target == ErrNoValue
}
