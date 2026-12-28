// The same measurements as bench/speed.bx, with Go's encoding/csv, and with
// gocsv for the rows that fill a type.
package main

import (
	"bytes"
	"encoding/csv"
	"fmt"
	"io"
	"os"
	"strings"
	"time"

	"github.com/gocarina/gocsv"
)

type Order struct {
	ID         int     `csv:"id"`
	Placed     string  `csv:"placed"`
	City       string  `csv:"city"`
	Address    string  `csv:"address"`
	PostalCode string  `csv:"postal_code"`
	Item       string  `csv:"item"`
	Quantity   int     `csv:"quantity"`
	Price      float64 `csv:"price"`
	Paid       bool    `csv:"paid"`
	Note       string  `csv:"note"`
}

type Stop struct {
	Day       int     `csv:"day"`
	Bus       int     `csv:"bus"`
	Stop      int     `csv:"stop"`
	Latitude  float64 `csv:"latitude"`
	Longitude float64 `csv:"longitude"`
	Late      int     `csv:"late"`
	People    int     `csv:"people"`
}

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func best(name string, size int, work func() int) {
	least := time.Hour
	answer := 0
	for turn := 0; turn < 7; turn++ {
		start := time.Now()
		answer = work()
		if took := time.Since(start); took < least {
			least = took
		}
	}
	fmt.Printf("%-22s %5d MB/s   (%d)\n", name, int64(size)*1000/least.Nanoseconds(), answer)
}

func main() {
	folder := os.Args[1]
	for _, name := range []string{"orders", "numbers"} {
		data := must(os.ReadFile(folder + "/" + name + ".csv"))
		best(name+", rows", len(data), func() int {
			r := csv.NewReader(bytes.NewReader(data))
			r.ReuseRecord = true
			n := 0
			for {
				_, err := r.Read()
				if err == io.EOF {
					return n - 1
				}
				if err != nil {
					panic(err)
				}
				n++
			}
		})
		best(name+", texts", len(data), func() int {
			return len(must(csv.NewReader(bytes.NewReader(data)).ReadAll()))
		})
		if name == "orders" {
			var items []Order
			best(name+", typed", len(data), func() int {
				items = nil
				if err := gocsv.UnmarshalBytes(data, &items); err != nil {
					panic(err)
				}
				return len(items)
			})
			best(name+", writing", len(data), func() int { return len(must(gocsv.MarshalString(&items))) })
		} else {
			var items []Stop
			best(name+", typed", len(data), func() int {
				items = nil
				if err := gocsv.UnmarshalBytes(data, &items); err != nil {
					panic(err)
				}
				return len(items)
			})
			best(name+", writing", len(data), func() int { return len(must(gocsv.MarshalString(&items))) })
		}
		rows := must(csv.NewReader(bytes.NewReader(data)).ReadAll())
		best(name+", writing texts", len(data), func() int {
			var out strings.Builder
			w := csv.NewWriter(&out)
			if err := w.WriteAll(rows); err != nil {
				panic(err)
			}
			return out.Len()
		})
	}
}
