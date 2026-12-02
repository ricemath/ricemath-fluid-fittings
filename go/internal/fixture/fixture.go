// Package fixture reads the shared tab-separated oracle fixtures.
package fixture

import (
	"encoding/csv"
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
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	reader := csv.NewReader(strings.NewReader(string(data)))
	reader.Comma, reader.Comment = '\t', '#'
	records, err := reader.ReadAll()
	if err != nil {
		return nil, fmt.Errorf("parse fixture: %w", err)
	}
	if len(records) == 0 {
		return nil, errors.New("fixture has no header")
	}
	return &Table{Columns: records[0], Rows: records[1:]}, nil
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
