// Package fixture reads the tab-separated fixture files of tests/fixtures.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds the column names and the rows of a fixture file.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a fixture file: lines that start with # are skipped, the first other
// line gives the column names, and every row must have the same field count.
func Read(path string) (*Table, error) {
	f, err := os.Open(path) //nolint:gosec // reason: the path is the fixture path of the caller
	if err != nil {
		return nil, err
	}
	defer func() { _ = f.Close() }()
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 0, 1<<16), 1<<24)
	t := &Table{}
	for n := 1; sc.Scan(); n++ {
		line := sc.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if t.Columns == nil {
			t.Columns = fields
			continue
		}
		if len(fields) != len(t.Columns) {
			return nil, fmt.Errorf("%s:%d: %d fields, want %d", path, n, len(fields), len(t.Columns))
		}
		t.Rows = append(t.Rows, fields)
	}
	if err := sc.Err(); err != nil {
		return nil, err
	}
	return t, nil
}

// Col returns the index of the column name, or -1.
func (t *Table) Col(name string) int {
	for i, c := range t.Columns {
		if c == name {
			return i
		}
	}
	return -1
}

// Float parses a field; "-" gives ok false.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, err
	}
	return v, true, nil
}

// Floats parses a comma list; "-" gives none.
func Floats(field string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, ",")
	out := make([]float64, 0, len(parts))
	for _, p := range parts {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
	return out, nil
}
