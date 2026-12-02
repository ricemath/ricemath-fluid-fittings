// Package fixture reads the shared tab-separated oracle fixtures.
package fixture

import (
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds the column names and the unparsed fields of each row.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects inconsistent row widths or a missing header.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Callers select the fixture file to read.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	for _, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(strings.TrimSuffix(line, "\r"), "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture row has %d fields, want %d", len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if len(data) == 0 || table.Columns == nil {
		return nil, errors.New("fixture has no header")
	}
	return table, nil
}

// Col returns the index of name, or -1 when absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number, including nan and signed inf; a dash means absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash means no list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, field := range fields {
		value, ok, err := Float(field)
		if err != nil {
			return nil, fmt.Errorf("list element %d: %w", i, err)
		}
		if !ok {
			return nil, fmt.Errorf("list element %d is absent", i)
		}
		values[i] = value
	}
	return values, nil
}
