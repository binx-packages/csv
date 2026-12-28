// Makes tests/data/go.jsonl: thousands of texts, most of them wrong
// somewhere, and what Go's encoding/csv makes of them.
//
//	go run . > ../../tests/data/go.jsonl
package main

import (
	"encoding/csv"
	"encoding/json"
	"errors"
	"math/rand"
	"os"
	"strings"
)

type Case struct {
	Text      string     `json:"text"`
	Separator string     `json:"separator"`
	Comment   string     `json:"comment"`
	Tolerant  bool       `json:"tolerant"`
	Uneven    bool       `json:"uneven"`
	Rows      [][]string `json:"rows"`
	// What was wrong: "quote" (one inside a cell), "after" (text after the
	// closing one), "width"; "" for nothing. Line and column from 1.
	Problem string `json:"problem"`
	Line    int    `json:"line"`
}

func main() {
	r := rand.New(rand.NewSource(20261228))
	out := json.NewEncoder(os.Stdout)
	out.SetEscapeHTML(false)
	pieces := []string{"a", "b", "12", "\"", "\"", "\"\"", ",", ",", ";", "\n", "\n", "\r\n", " ", "é", "#", "\t"}
	for i := 0; i < 6000; i++ {
		c := Case{Separator: []string{",", ";", "\t"}[r.Intn(3)], Tolerant: r.Intn(2) == 0, Uneven: r.Intn(3) != 0}
		if r.Intn(4) == 0 {
			c.Comment = "#"
		}
		var text strings.Builder
		for n := r.Intn(24); n > 0; n-- {
			piece := pieces[r.Intn(len(pieces))]
			if r.Intn(12) == 0 {
				piece = "\"" + piece + piece + "\"" + c.Separator
			}
			text.WriteString(piece)
		}
		c.Text = text.String()
		read := csv.NewReader(strings.NewReader(c.Text))
		read.Comma = rune(c.Separator[0])
		read.LazyQuotes = c.Tolerant
		if c.Comment != "" {
			read.Comment = '#'
		}
		if c.Uneven {
			read.FieldsPerRecord = -1
		}
		rows, err := read.ReadAll()
		c.Rows = rows
		var wrong *csv.ParseError
		if errors.As(err, &wrong) {
			c.Rows = nil
			c.Line = wrong.Line
			switch wrong.Err {
			case csv.ErrBareQuote:
				c.Problem = "quote"
			case csv.ErrQuote:
				c.Problem = "after"
			case csv.ErrFieldCount:
				c.Problem = "width"
			}
		}
		if c.Rows == nil {
			c.Rows = [][]string{}
		}
		// Go turns \r\n in quotes into \n, which this package doesn't.
		if strings.Contains(c.Text, "\r\n") && carries(c.Rows) {
			continue
		}
		if err := out.Encode(c); err != nil {
			panic(err)
		}
	}
}

// Whether a line end is in a cell.
func carries(rows [][]string) bool {
	for _, row := range rows {
		for _, cell := range row {
			if strings.ContainsAny(cell, "\r\n") {
				return true
			}
		}
	}
	return false
}
