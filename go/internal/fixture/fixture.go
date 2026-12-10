// Package fixture reads the shared generated reference tables without changing tolerances.
package fixture

import (
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// Table holds the column names and the tab-separated data rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects data rows with a different field count.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	return Parse(path, data)
}

// Parse reads table text; name only appears in error messages.
func Parse(path string, data []byte) (*Table, error) {
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		if table.Columns == nil {
			if line == "" {
				return nil, fmt.Errorf("fixture %s: empty header", path)
			}
			table.Columns = strings.Split(line, "\t")
			continue
		}
		fields := strings.Split(line, "\t")
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture %s line %d: got %d fields, want %d", path, i+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture %s: missing header", path)
	}
	return table, nil
}

// Col returns the index of name, or -1 if it is absent.
func (t *Table) Col(name string) int {
	return slices.Index(t.Columns, name)
}

// Float parses a numeric field; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated numeric list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, sep)
	values := make([]float64, len(parts))
	for i, part := range parts {
		value, err := strconv.ParseFloat(part, 64)
		if err != nil {
			return nil, fmt.Errorf("fixture list field %d: %w", i, err)
		}
		values[i] = value
	}
	return values, nil
}
