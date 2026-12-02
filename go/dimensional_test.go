package dimensional

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dimensional-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	for line := range strings.SplitSeq(string(data), "\n") {
		if strings.HasPrefix(line, "version = ") {
			if strings.TrimPrefix(line, "version = ") != fmt.Sprintf("%q", Version) {
				t.Fatalf("version mismatch: %s", line)
			}
			return
		}
	}
	t.Fatal("missing Cargo version")
}

func TestModule(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-dimensional-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module declaration: %s", data)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "rho", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "overflow"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input rho: must be finite"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: overflow"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("other")) || tc.err.Error() != tc.text {
			t.Fatalf("error contract failed: %v", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtures(t *testing.T) {
	for _, tc := range []struct {
		name, columns string
		rows          int
	}{
		{"exact.tsv", "function\targs\terror\tvalue\tx", 501},
		{"values.tsv", "function\targs\terror\to\tscale\tk\tx\tmono\tgroup", 660},
		{"values_f32.tsv", "function\targs\terror\to\tscale\tk\tx\tmono\tgroup", 660},
	} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.name)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || strings.Join(table.Columns, "\t") != tc.columns {
				t.Fatalf("unexpected table: %d rows, %v", len(table.Rows), table.Columns)
			}
			for i, name := range table.Columns {
				if table.Col(name) != i {
					t.Fatalf("column %s", name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("absent column found")
			}
		})
	}
}

func TestReaderRejectsBadRows(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\nmissing\n", "a\tb\nx\ty\tz\n", "# no header\n", ""} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Fatal("accepted absent file")
	}
}

func TestFloatFields(t *testing.T) {
	for _, text := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		value, ok, err := fixture.Float(text)
		switch text {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		case "bad":
			if err == nil {
				t.Fatal("accepted bad number")
			}
		default:
			if err != nil || !ok || (text == "nan" && !math.IsNaN(value)) || (text == "inf" && !math.IsInf(value, 1)) || (text == "-inf" && !math.IsInf(value, -1)) || (text == "1.25" && value != 1.25) {
				t.Fatalf("parse %q: %v, %v, %v", text, value, ok, err)
			}
		}
	}
}

func TestFloatLists(t *testing.T) {
	values, err := fixture.Floats("1;2.5;-3", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1, 2.5, -3}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err = fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, text := range []string{"1,bad", "1,-", ""} {
		if _, err = fixture.Floats(text, ","); err == nil {
			t.Fatalf("accepted bad list %q", text)
		}
	}
}
