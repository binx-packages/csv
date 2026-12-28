// Makes tests/data/rust.jsonl: random rows, written by the csv crate, and
// random texts in many formats, read by it.
//
//     cargo run --release > ../../tests/data/rust.jsonl
use csv::{QuoteStyle, ReaderBuilder, Terminator, Trim, WriterBuilder};
use serde_json::json;

struct Random(u64);

impl Random {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % below
    }
}

const PIECES: [&str; 18] = [
    "a", "Laval", "12", "-3.50", "1e5", "\"", "'", ",", ";", "\t", "\n", "\r\n", " ", "é", "\\", "#", "|", "x y",
];

fn cell(r: &mut Random) -> String {
    (0..r.next(5)).map(|_| PIECES[r.next(PIECES.len())]).collect()
}

fn main() {
    let mut r = Random(20261228);
    for _ in 0..3000 {
        let width = 1 + r.next(4);
        let rows: Vec<Vec<String>> = (0..1 + r.next(4)).map(|_| (0..width).map(|_| cell(&mut r)).collect()).collect();
        let separator = [",", ";", "\t", "|"][r.next(4)];
        let quote = ["\"", "'"][r.next(2)];
        let end = ["\n", "\r\n", "~"][r.next(3)];
        let (style, quoting) = [
            (QuoteStyle::Necessary, "when-needed"),
            (QuoteStyle::Necessary, "when-needed"),
            (QuoteStyle::Always, "always"),
            (QuoteStyle::NonNumeric, "texts"),
        ][r.next(4)];
        let doubled = r.next(3) != 0;
        let mut b = WriterBuilder::new();
        b.delimiter(separator.as_bytes()[0]).quote(quote.as_bytes()[0]).quote_style(style).double_quote(doubled).escape(b'\\');
        b.terminator(match end {
            "\n" => Terminator::Any(b'\n'),
            "\r\n" => Terminator::CRLF,
            _ => Terminator::Any(b'~'),
        });
        let mut w = b.from_writer(vec![]);
        for row in &rows {
            w.write_record(row).unwrap();
        }
        let text = String::from_utf8(w.into_inner().unwrap()).unwrap();
        println!(
            "{}",
            json!({"what": "write", "text": text, "separator": separator, "quote": quote, "end": end,
                   "quoting": quoting, "doubled": doubled, "escape": if doubled { "" } else { "\\" }, "trim": "nothing", "rows": rows})
        );
    }

    // Texts put together here, with quotes and blank lines where none are
    // needed, and read by the crate.
    for _ in 0..3000 {
        let separator = [",", ";", "\t", "|"][r.next(4)];
        let quote = ["\"", "'", ""][r.next(3)];
        let end = ["\n", "\r\n", "~", "\r"][r.next(4)];
        let doubled = r.next(3) != 0 || quote.is_empty();
        let trim = ["nothing", "nothing", "cells"][r.next(3)];
        let mut text = String::new();
        for _ in 0..r.next(5) {
            for k in 0..1 + r.next(4) {
                if k > 0 {
                    text += separator;
                }
                let mut c = cell(&mut r);
                if trim == "cells" {
                    // The crate also takes away what is inside the quotes.
                    c = c.trim().to_string();
                }
                let odd = |c: &str| {
                    c.contains(separator) || c.contains(['\n', '\r', '~']) || !quote.is_empty() && c.contains(quote) || c.contains('\\') && !doubled
                };
                if !quote.is_empty() && (r.next(4) == 0 || odd(&c)) {
                    let inside = if doubled { c.replace(quote, &quote.repeat(2)) } else { c.replace('\\', "\\\\").replace(quote, &format!("\\{quote}")) };
                    let after = if trim == "cells" { [" ", ""][r.next(2)] } else { "" };
                    text += &format!("{quote}{inside}{quote}{after}");
                } else if !odd(&c) {
                    text += &c;
                }
            }
            text += end;
            if r.next(6) == 0 {
                text += end;
            }
        }
        if r.next(3) == 0 {
            text.truncate(text.trim_end_matches(['\n', '\r', '~']).len());
        }
        let mut b = ReaderBuilder::new();
        b.delimiter(separator.as_bytes()[0]).has_headers(false).flexible(true).double_quote(doubled);
        if quote.is_empty() {
            b.quoting(false);
        } else {
            b.quote(quote.as_bytes()[0]);
        }
        if !doubled {
            b.escape(Some(b'\\'));
        }
        if end == "~" {
            b.terminator(Terminator::Any(b'~'));
        }
        if trim == "cells" {
            b.trim(Trim::Fields);
        }
        let rows: Vec<Vec<String>> = b.from_reader(text.as_bytes()).records().map(|x| x.unwrap().iter().map(String::from).collect()).collect();
        println!(
            "{}",
            json!({"what": "read", "text": text, "separator": separator, "quote": quote, "end": if end == "\r" { "\n" } else { end },
                   "quoting": "when-needed", "doubled": doubled, "escape": if doubled { "" } else { "\\" }, "trim": trim, "rows": rows})
        );
    }
}
