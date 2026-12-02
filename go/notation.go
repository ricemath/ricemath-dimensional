package dimensional

import (
	"math"
	"strconv"
	"strings"
)

var baseSymbols = [...]string{"M", "L", "T", "I", "Θ", "N", "J"}

// FormatDimension writes M^e0 L^e1 T^e2 I^e3 Θ^e4 N^e5 J^e6 to buf in base
// order, omitting zero powers and ^1; dimensionless is "1". The text describes
// units. ErrInvalidInput (buf) means insufficient bytes. Every int32 is valid.
func FormatDimension(d Dimension, buf []uint8) (string, error) {
	written := 0
	for i, exponent := range d.Exponents {
		if exponent == 0 {
			continue
		}
		parts := []string{baseSymbols[i]}
		if written != 0 {
			parts = append([]string{" "}, parts...)
		}
		if exponent != 1 {
			parts = append(parts, "^")
			value := int64(exponent)
			if value < 0 {
				parts = append(parts, "-")
				value = -value
			}
			parts = append(parts, strconv.FormatInt(value, 10))
		}
		for _, part := range parts {
			if err := appendNotation(buf, &written, part); err != nil {
				return "", err
			}
		}
	}
	if written == 0 {
		if err := appendNotation(buf, &written, "1"); err != nil {
			return "", err
		}
	}
	return string(buf[:written]), nil
}

func appendNotation(buf []byte, written *int, text string) error {
	if len(text) > len(buf)-*written {
		return &InvalidInputError{Name: "buf", Reason: "is too short for the text"}
	}
	copy(buf[*written:], text)
	*written += len(text)
	return nil
}

// ParseDimension sums symbol powers from M L T I Θ N J (Theta aliases Θ).
// Powers are signed ASCII int32 decimals; separators are space, * and ·.
// The result describes units. ErrInvalidInput (text) means invalid grammar;
// ErrNoValue means a repeated symbol's running sum exceeds int32.
func ParseDimension(text string) (Dimension, error) {
	tokens := strings.FieldsFunc(text, func(r rune) bool { return r == ' ' || r == '*' || r == '·' })
	if len(tokens) == 0 {
		return Dimension{}, invalidText()
	}
	if tokens[0] == "1" {
		if len(tokens) == 1 {
			return Dimension{}, nil
		}
		return Dimension{}, invalidText()
	}
	var out Dimension
	for _, token := range tokens {
		symbol, power, hasPower := strings.Cut(token, "^")
		exponent := int64(1)
		if hasPower {
			value, err := notationExponent(power)
			if err != nil {
				return Dimension{}, err
			}
			exponent = value
		}
		if symbol == "Theta" {
			symbol = "Θ"
		}
		index := -1
		for i, base := range baseSymbols {
			if base == symbol {
				index = i
				break
			}
		}
		if index < 0 {
			return Dimension{}, invalidText()
		}
		sum := int64(out.Exponents[index]) + exponent
		if sum < math.MinInt32 || sum > math.MaxInt32 {
			return Dimension{}, tooLarge()
		}
		out.Exponents[index] = int32(sum)
	}
	return out, nil
}

func notationExponent(text string) (int64, error) {
	digits := text
	if strings.HasPrefix(digits, "+") || strings.HasPrefix(digits, "-") {
		digits = digits[1:]
	}
	if digits == "" {
		return 0, invalidText()
	}
	for _, digit := range []byte(digits) {
		if digit < '0' || digit > '9' {
			return 0, invalidText()
		}
	}
	value, err := strconv.ParseInt(text, 10, 32)
	if err != nil {
		return 0, invalidText()
	}
	return value, nil
}

func invalidText() error {
	return &InvalidInputError{Name: "text", Reason: "must follow the dimension notation grammar"}
}
