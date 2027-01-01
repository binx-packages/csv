# csv

Reads and writes files of rows, like the ones spreadsheets, banks and databases give, for [BinX](https://binx-lang.org). Rows become values of your own types, and back.

```binx
import csv

let rows = csv.read("city,total\nMontreal,12.50\n\"Laval, QC\",7.25\n")
for row in rows.all() {
  print("{row.text("city")}: {row.decimal("total")}")      // Montreal: 12.50, then Laval, QC: 7.25
}

let text = csv.write([["city", "total"], ["Laval, QC", "7.25"]])
print(text)                                                 // city,total and "Laval, QC",7.25
```

- **Fast**: it reads 1.3 GB of rows in a second, faster than Go and Rust. [Writing is slower than in Rust](#speed), and sometimes than in Go.
- **Rows into your types**, and back, with `#[Row]`.
- **It says where**: `line 3, column "count": "twelve" isn't a whole number`.
- **Any dialect**: `;`, tabs, `'`, `\"`, comments, `12,50`, files that aren't quite right. It can [guess](#guessing-the-format).
- **Files bigger than the memory**, a piece at a time, and it can go on another day from where it stopped.
- **Safe for spreadsheets**: a setting keeps a cell like `=HYPERLINK(...)` from being run.
- **No permission**: it works on text and bytes. Your program opens the file.

## Installing

```sh
binx add github.com/binx-packages/csv
```

## Contents

- [Reading](#reading)
- [Rows into a type](#rows-into-a-type)
- [Writing](#writing)
- [Files bigger than the memory](#files-bigger-than-the-memory)
- [When something is wrong](#when-something-is-wrong)
- [Every setting](#every-setting)
- [Guessing the format](#guessing-the-format)
- [Files for spreadsheets](#files-for-spreadsheets)
- [Texts that aren't UTF-8](#texts-that-arent-utf-8)
- [Compared with Go, Rust and PHP](#compared-with-go-rust-and-php)
- [Speed](#speed)
- [How it works](#how-it-works)
- [Limits](#limits)
- [Tests](#tests)

## Reading

The first row has the names of the columns. A row is asked by name:

```binx
let rows = csv.read("id,city,paid\n1,Montreal,true\n2,,false\n")
let first = rows.row(0)
print(first.int("id") + 1)              // 2
print(first.text("city"))               // Montreal
print(rows.row(1).is_empty("city"))     // true
```

| `csv.` | |
|---|---|
| `read(text)`, `read_with(text, format)` | All the rows of a text |
| `read_bytes(data)`, `read_bytes_with(data, format)` | The same for bytes, which [may not be UTF-8](#texts-that-arent-utf-8) |
| `lists(text)`, `lists_with(text, format)` | Every row as a `List[String]`, the first one too, as `str_getcsv` for a whole file |
| `stream(...)`, `stream_with(...)`, `resume(...)` | [A piece at a time](#files-bigger-than-the-memory) |
| `format(kind)` | A [format with a name](#every-setting) |
| `guess(text)`, `guess_bytes(data)` | The [format of a file](#guessing-the-format) |

What `read` gives, a `csv.Rows`:

| | |
|---|---|
| `rows.len()`, `rows.names()`, `rows.format()` | How many rows, the names of the columns, and how it was read |
| `rows.row(i)`, `rows.all()` | One row, from 0. All, for a `for` |
| `rows.texts(name)`, `.ints(name)`, `.floats(name)`, `.decimals(name)` | A whole column. The fastest way to its numbers |
| `rows.lists()` | Every row as a list of its cells |
| `rows.place(name)` | Which column it is, from 0 |
| `rows.problems` | Rows that were [left out](#when-something-is-wrong) |

And a row, a `csv.Record`:

| | |
|---|---|
| `row.text(name)`, `.int`, `.float`, `.decimal`, `.bool`, `.time`, `.bytes` | A cell by its column's name |
| `row.is_empty(name)` | Whether it has nothing in it |
| `row.cell(i)`, `row.cells()`, `row.len()` | Cells by their place, from 0 |
| `row.map()` | A `Map[String, String]` by name |
| `row.position()` | [Where it is in the file](#files-bigger-than-the-memory) |

## Rows into a type

```binx
import csv.{Column, Row}

#[Row]
type Order {
  id: Int = 0
  city: String = ""

  #[Column(name: "Total (CAD)")]
  total: Decimal = 0.0
  note: String? = none
}

let orders = Order.from_csv("id,city,Total (CAD),note\n1,Montreal,12.50,\n")
print(orders[0].total)                  // 12.50
print(Order.to_csv(orders))             // the same text again
```

A field takes the column with its name, wherever it is, and other columns are passed over. Every field has a default value because BinX asks for one for a mark like this; a column that isn't there is still a failure, unless the field is `optional` or has a `?`.

A field is a `String`, `Int`, `Float`, `Decimal`, `Bool`, `time.Time` or an enum with texts, or one of these with `?`, which is `none` when the cell is empty. Any other type is read from JSON in the cell, and written so.

| `#[Column(...)]` | Default | |
|---|---|---|
| `name` | `""` | The column's name in the file, when it isn't the field's |
| `alias` | `""` | Another name that is read too, an old one for example |
| `place` | `-1` | Which column it is, from 0, whatever its name |
| `skip` | `false` | Not read and not written |
| `optional` | `false` | Without the column, or with an empty cell, the field keeps its default |
| `layout` | `""` | How a `time.Time` is written, as `"DD/MM/YYYY"` |

What the mark adds:

| | |
|---|---|
| `Order.from_csv(text)`, `Order.from_csv_with(text, format)` | A `List[Order]` |
| `Order.from_rows(rows)` | The same from rows you have, as those of a stream |
| `Order.checked_rows(rows)` | The rows that fit, `items`, and [what is wrong](#when-something-is-wrong) with the others, `problems` |
| `Order.to_csv(orders)`, `Order.to_csv_with(orders, format)` | The text, after a row with the names |
| `Order.csv_names()` | The names of the columns |
| `order.csv_into(writer)` | Adds one to a [writer](#writing): `w = order.csv_into(w)` |

A file without names has its columns in the order of the fields: `csv.Format(header: false)`.

## Writing

`csv.write(rows)` takes a `List[List[String]]`, and `Order.to_csv(orders)` your types. For the rest there is a writer, a cell at a time:

```binx
var w = csv.writer()
w.row(["item", "price"])
w.text("bagel, sésame")
w.decimal(4.50)
w.end_row()
print(w.text_so_far())                  // item,price and "bagel, sésame",4.50
```

| | |
|---|---|
| `w.row(cells)` | A row of texts |
| `w.text(s)`, `.int(n)`, `.float(x)`, `.decimal(d)`, `.bool(b)`, `.time(t)`, `.time_as(t, layout)` | One cell |
| `w.nothing()` | An empty one, or what the format writes for `none` |
| `w.raw(bytes)` | A cell that may not be UTF-8 |
| `w.end_row()` | The row is whole |
| `w.text_so_far()`, `w.bytes()` | What was written |
| `w.clear()` | Forgets it and goes on, for a big file |
| `w.len()` | How many rows were written, the forgotten ones too |

`csv.writer_with(format)` and `csv.write_with(rows, format)` take the [settings](#every-setting). Quotes go around a cell that needs them. Every row must have as many cells as the first one.

A row that can't be written is told when you take the text, with its number: a function that changes a value can't fail in BinX.

A big file goes out in pieces:

```binx
let out = fs.create("numbers.csv")
var w = csv.writer()
w.row(["n", "square"])
for n in 0..100_000 {
  w.int(n)
  w.int(n * n)
  w.end_row()
  if n % 10_000 == 0 {
    out.write_block(w.bytes())
    w.clear()
  }
}
out.write_block(w.bytes())
out.close()
```

## Files bigger than the memory

`csv.stream` asks a function of yours for the next bytes, and gives rows as they come: several thousand at once, never half a row.

```binx
let file = fs.open("orders.csv")
let stream = csv.stream(fn() => file.read_block(262_144))
var total: Decimal = 0.0
while true {
  match stream.next()? {
    some(rows) -> for d in rows.decimals("total") {
      total += d
    }
    none -> break
  }
}
print(total)
```

The bytes can come from anywhere: a file, an upload, an archive. `Order.from_rows(rows)` makes your types of a piece.

A row knows where it starts, and reading can go on from there another day. A `csv.Position` can be kept as JSON:

```binx
let file = fs.open("orders.csv")
let stream = csv.stream(fn() => file.read_block(262_144))
let _ = stream.next()
let at = stream.position()              // after the rows it gave
print("{at.rows} rows so far, up to line {at.line}")

let again = fs.open("orders.csv")
again.seek(at.byte)
let rest = csv.resume(fn() => again.read_block(262_144), csv.Format(), at)
match rest.next()? {
  some(rows) -> print("{rows.len()} more")
  none -> print("that was all")
}
```

## When something is wrong

Reading fails with `Invalid`, and says the line, and the letter or the column:

```binx
match csv.read("a,b\n1,2\n1,2,3\n") {
  ok(rows) -> print(rows.len())
  err(e) -> print(e.message)            // line 3: 3 cells, where there should be 2...
}
```

`e.fields` has the same for a program: `line`, `row` and `column`.

To take what is good and list the rest, as after an upload:

```binx
import csv.{Row}

#[Row]
type Item {
  name: String = ""
  count: Int = 0
}

let text = "name,count\nlatte,2\nbagel,twelve\nx,y,z\nmuffin,3\n"
let read = Item.checked_rows(csv.read_with(text, csv.Format(wrong_rows: "skipped")))
print(read.items.len())                 // 2
for p in read.problems {
  print(p.text())                       // line 3, column "count": "twelve" isn't a whole number
}                                       // line 4: 3 cells, where there should be 2...
```

A `csv.Problem` has `line`, `row`, `column`, `letter`, `message` and `text()`.

For files made by careless programs, `csv.Format(tolerant: true)` takes a quote that is out of place as text, as Go's `LazyQuotes`, and `csv.Format(uneven: true)` takes rows of any length.

## Every setting

`csv.Format(...)` says how the file is written:

| | Default | |
|---|---|---|
| `separator` | `","` | Between two cells: up to 8 bytes, as `"::"` |
| `quote` | `"\""` | Around a cell that has a separator or a line end in it. `""`: none |
| `escape` | `""` | Before a quote that belongs to the text, as `"\\"` |
| `doubled` | `true` | A quote written twice is one that belongs to the text |
| `codes` | `false` | The escape counts outside quotes too, and `\n`, `\t`, `\0` are signs: MySQL and PostgreSQL write so |
| `row_end` | `"\n"` | Ends each row that is written. Reading takes `\n`, `\r\n` and `\r` for the same; any other sign is the only one that ends a row |
| `comment` | `""` | Lines that start with this are passed over |
| `header` | `true` | The first row has the names |
| `names` | `[]` | The names, for a file without them, or instead of its own |
| `skip_lines` | `0` | So many lines come before the first row |
| `width` | `0` | The cells every row must have. 0: as many as the first |
| `uneven` | `false` | Rows may have different numbers of cells |
| `trim` | `"nothing"` | Where spaces and tabs at both ends are left out: `"names"`, `"cells"` or `"all"`. Never inside quotes |
| `tolerant` | `false` | Quotes that are out of place are text |
| `blank_lines` | `false` | A blank line is a row with one empty cell, and isn't passed over |
| `wrong_rows` | `"refused"` | `"skipped"`: goes on without them, and lists them in `rows.problems` |
| `largest_row` | `67_108_864` | A stream keeps at most so many bytes while it waits for the end of a row |
| `loose_names` | `false` | `Postal code`, `postal-code` and `postal_code` are the same name |
| `empty` | `""` | How `none` is written, as `"NULL"` |
| `yes`, `no` | `"true"`, `"false"` | How a `Bool` is written. Reading takes `true`, `false`, `1` and `0` too |
| `dates` | `""` | How a `time.Time` is written, as `"DD/MM/YYYY"`. `""`: as `2026-12-28T09:30:00Z` |
| `decimal_comma` | `false` | `12,50` is a number. Reading takes `1 234,50` too |
| `quoting` | `"when-needed"` | `"always"`, `"texts"` (all but the numbers), `"never"` (writing fails if a cell needs them) |
| `formulas` | `"kept"` | `"marked"`, `"forbidden"`: see [Files for spreadsheets](#files-for-spreadsheets) |
| `formula_mark` | `"'"` | What `"marked"` puts before one |
| `bom` | `false` | Writes the three bytes that tell Excel the file is UTF-8. Reading always passes over them |

`csv.format("semicolon")` is a format by its name: `comma`, `semicolon`, `tab`, `pipe`, `ascii` (the signs 31 and 30, which no text has), `mysql` (`select ... into outfile`) and `postgres` (`copy ... to`). It's a value, so change what you like:

```binx
var french = csv.format("semicolon")
french.decimal_comma = true
french.dates = "DD/MM/YYYY"
let rows = csv.read_with("ville;total;le\nLaval;1 234,50;28/12/2026\n", french)
print(rows.row(0).decimal("total"))     // 1234.50
print(rows.row(0).time("le").iso())     // 2026-12-28T00:00:00Z
```

## Guessing the format

```binx
let text = "ville;total\r\nMontréal;12,50\r\nLaval;7,25\r\n"
let format = csv.guess(text)
print(format.separator)                 // ;
print(format.decimal_comma)             // true
print(csv.read_with(text, format).len())    // 2
```

It reads the first 64 KB in every likely way (`,` `;` tab `|` `~` `^` `:`, with `"` or `'`, with `\` or without), and keeps the one that makes the most even table. It also finds the line's end, spaces after the separators, prices with a comma, and a first line `sep=;`, which is for Excel. It can't tell whether the first row has names, or which lines are comments: say so yourself.

## Files for spreadsheets

A cell that starts with `=`, `+`, `-` or `@` is a formula for Excel, LibreOffice and Google Sheets. Somebody who types `=HYPERLINK(...)` as a name in your form could have it run on the computer of whoever opens your export. When people's texts go into a file that a spreadsheet will open:

```binx
let rows = [["name", "seats"], ["=1+1", "-4"]]
print(csv.write_with(rows, csv.Format(formulas: "marked", bom: true)))      // '=1+1,-4
```

`"marked"` puts a `'` before such a text, which spreadsheets show as text, and reading with the same setting takes it away. Numbers like `-4` stay numbers. `"forbidden"` makes writing fail instead. The default is `"kept"`, since most files are for programs, which would see the `'`.

## Texts that aren't UTF-8

A `String` is always UTF-8. `csv.read_bytes` takes a file with any bytes: numbers and dates are read as usual, `row.bytes("city")` gives a cell as it is, and `row.text("city")` fails and says so when the cell isn't UTF-8. For a file in Windows-1252 or UTF-16, turn it into text first with the [text](https://github.com/binx-packages/text) package: `csv.read(text.decode_windows1252(data))`. The body of a web request may hold any bytes too, and `csv.read(req.body)` reads it in the same way.

Writing takes such bytes with `w.raw(bytes)`. Then take `w.bytes()`, not `w.text_so_far()`.

## Compared with Go, Rust and PHP

| | csv | Rust (csv) | Go (encoding/csv) | PHP (league/csv) |
|---|---|---|---|---|
| Separator, quote | yes | yes | separator | yes |
| Separator of several signs | yes | no | no | no |
| Escape, no quotes, any row end | yes | yes | no | escape |
| Comments | yes | yes | yes | no |
| Spaces left out | yes | yes | before a cell | no |
| Quotes out of place as text | yes | always | `LazyQuotes` | always |
| Rows of any length | yes | `flexible` | yes | yes |
| Formats of MySQL and PostgreSQL | yes | no | no | no |
| Rows into types and back | `#[Row]` | serde | gocsv | reading |
| Column by any of two names | `alias` | serde | gocsv | no |
| Dates, prices with a comma | yes | write it yourself | write it yourself | dates |
| Whole columns as numbers | yes | no | no | no |
| The line of a wrong cell | yes, and the column's name | yes, and the column's number | yes | no |
| Every problem at once | yes | go on by yourself | no | no |
| Files bigger than the memory | yes | yes | yes | yes |
| Go on from a position | yes | yes | no | by rows |
| An index of a file, on disk | no | csv-index | no | no |
| Guess the format | yes | no | no | counts of a separator |
| Formulas marked | yes | no | no | `EscapeFormula` |
| Byte-order mark | read and written | read | no | read and written |
| Filter, sort, HTML | no: a loop does it | no | no | yes |

If you come from there:

| There | Here |
|---|---|
| `csv.NewReader(f).ReadAll()` | `csv.lists(text)` |
| `r.Comma = ';'`, `r.FieldsPerRecord = -1`, `r.LazyQuotes` | `csv.Format(separator: ";", uneven: true, tolerant: true)` |
| `gocsv.UnmarshalBytes(data, &orders)`, `csv:"total"` | `Order.from_csv(text)`, `#[Column(name: "total")]` |
| `ReaderBuilder::new().delimiter(b';')`, `flexible(true)` | `csv.Format(separator: ";", uneven: true)` |
| `reader.deserialize()`, `writer.serialize(order)` | `Order.from_csv(text)`, `w = order.csv_into(w)` |
| `reader.seek(position)` | `csv.resume(more, format, position)` |
| `Reader::from($path)->setHeaderOffset(0)->getRecords()` | `csv.read(text).all()`, and `row.map()` |
| `$writer->addFormatter(new EscapeFormula())` | `csv.Format(formulas: "marked")` |
| `fgetcsv($file)` | `stream.next()`, which gives many rows |

Two differences to know: a line end inside quotes stays as it is, where Go turns `\r\n` into `\n`; and a `\r` alone ends a row, as in Rust, where Go takes it as text.

## Speed

Megabytes of the file in a second, more is better, on an Apple M1 with macOS. "Tuned" is `binx build --unchecked`. Three runs of each, taking turns, the best one kept: `bench/run.sh`. Other programs were running, on 8 cores (a load of 79 at the end), so expect a tenth more or less.

| MB/s | csv | csv (tuned) | Go | Rust |
|---|---|---|---|---|
| orders, rows | 1,265 | 1,331 | 562 | 919 |
| orders, rows of a stream | 697 | 727 | - | - |
| orders, texts | 428 | 444 | 442 | 229 |
| orders, typed | 354 | 372 | 150 | 276 |
| orders, writing | 281 | 307 | 230 | 584 |
| orders, writing texts | 323 | 340 | 448 | 755 |
| numbers, rows | 1,061 | 1,117 | 298 | 806 |
| numbers, rows of a stream | 681 | 706 | - | - |
| numbers, texts | 287 | 296 | 220 | 146 |
| numbers, typed | 293 | 317 | 52 | 297 |
| numbers, writing | 243 | 260 | 94 | 286 |
| numbers, one column | 781 | 835 | - | - |
| numbers, writing texts | 357 | 364 | 334 | 557 |

Orders are 400,000 rows of 10 cells, 46 MB, with quotes in two rows of five. Numbers are 1,000,000 rows of 7 numbers, 38 MB. Go is encoding/csv, and gocsv 1.0.2 for the types, with Go 1.25.4; Rust is csv 1 with serde and Rust 1.100.1. "Rows" finds the cells and makes nothing of them. "Texts" is a list of texts for each row.

- **Reading rows** is 1.3 times as fast as in Rust, and 2 to 3.5 times as fast as in Go. Reading texts is as fast as in Go or faster.
- **Reading types** is as fast as Rust's serde or faster, and 2 to 5 times as fast as gocsv.
- **Writing types** is faster than gocsv, and slower than Rust: half its speed for texts, five sixths for numbers.
- **Writing lists of texts** is slower than in Rust, and also than in Go when many rows have quotes (323 against 448). Without them it's a little faster than Go.
- One column of numbers is the fastest way to add something up: `rows.floats("latitude")`.

## How it works

- The file is read eight bytes at a time, looking for separators, quotes and line ends. What is kept is where each cell is: one number for each. A text or a number is made when you ask for it.
- For a type, all its numbers are read together, a few thousand rows at a time, before any value is made.
- Lines are only counted when a message needs one, which costs nothing when a file is right.
- A stream that finds no whole row waits for twice as much data before it looks again. So a long row in small pieces takes no more than twice the time.

## Limits

- **A text or a piece has up to 512 MB.** For more, use a stream: it has no limit but the size of a row.
- **No index on disk**, as csv-index in Rust, to jump to row 1,000,000. Keep the `position()` of some rows instead.
- **No filtering, sorting, HTML or RFC 7111**, which league/csv has. A loop does the first two.
- **`"` inside a cell that isn't in quotes is refused**, unless the format is `tolerant`. RFC 4180 says so; Rust and PHP take it.
- **An empty cell in quotes** (`""`) and one without are the same, unless `empty` has a text.
- **An `Int` has 64 bits**: a longer number is refused, not rounded. A `Decimal` holds longer ones.

## Tests

`./test.sh` runs the tests and requires every line of the package to run. Some of what they do:

- **Go**: 5,398 random texts, most of them wrong somewhere, and what `encoding/csv` makes of them, whole and a byte at a time.
- **Rust**: 3,000 lists of rows, which must be written with the same bytes as the csv crate does, and 3,000 texts in many formats that it reads.
- **20,000 random texts in random formats**, new ones in each run, that must give the same whole and in pieces. And 20,000 random rows that must come back as they were.
- **Texts written to be slow**: ten times as long may not take a hundred times as long.

`tools/make.sh` makes the files again.

## License

[Apache License, Version 2.0](LICENSE). [NOTICE](NOTICE) names what was made with the work of others.
