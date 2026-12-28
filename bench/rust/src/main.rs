// The same measurements as bench/speed.bx, with Rust's csv crate and serde.
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Deserialize, Serialize)]
struct Order {
    id: i64,
    placed: String,
    city: String,
    address: String,
    postal_code: String,
    item: String,
    quantity: i64,
    price: f64,
    paid: bool,
    note: String,
}

#[derive(Deserialize, Serialize)]
struct Stop {
    day: i64,
    bus: i64,
    stop: i64,
    latitude: f64,
    longitude: f64,
    late: i64,
    people: i64,
}

fn best<F: FnMut() -> usize>(name: String, size: usize, mut work: F) {
    let mut least = u128::MAX;
    let mut answer = 0;
    for _ in 0..7 {
        let start = Instant::now();
        answer = work();
        least = least.min(start.elapsed().as_nanos());
    }
    println!("{name:<22} {:>5} MB/s   ({answer})", size as u128 * 1000 / least);
}

fn typed<T: serde::de::DeserializeOwned>(data: &[u8]) -> Vec<T> {
    csv::Reader::from_reader(data).deserialize().map(|x| x.unwrap()).collect()
}

fn written<T: Serialize>(items: &[T]) -> usize {
    let mut w = csv::Writer::from_writer(vec![]);
    for x in items {
        w.serialize(x).unwrap();
    }
    w.into_inner().unwrap().len()
}

fn main() {
    let folder = std::env::args().nth(1).unwrap();
    for name in ["orders", "numbers"] {
        let data = std::fs::read(format!("{folder}/{name}.csv")).unwrap();
        best(format!("{name}, rows"), data.len(), || {
            let mut r = csv::Reader::from_reader(&data[..]);
            let mut row = csv::ByteRecord::new();
            let mut n = 0;
            while r.read_byte_record(&mut row).unwrap() {
                n += 1;
            }
            n
        });
        best(format!("{name}, texts"), data.len(), || {
            let mut r = csv::ReaderBuilder::new().has_headers(false).from_reader(&data[..]);
            let rows: Vec<Vec<String>> = r.records().map(|x| x.unwrap().iter().map(String::from).collect()).collect();
            rows.len()
        });
        if name == "orders" {
            best(format!("{name}, typed"), data.len(), || typed::<Order>(&data).len());
            let items = typed::<Order>(&data);
            best(format!("{name}, writing"), data.len(), || written(&items));
        } else {
            best(format!("{name}, typed"), data.len(), || typed::<Stop>(&data).len());
            let items = typed::<Stop>(&data);
            best(format!("{name}, writing"), data.len(), || written(&items));
        }
        let mut r = csv::ReaderBuilder::new().has_headers(false).from_reader(&data[..]);
        let rows: Vec<Vec<String>> = r.records().map(|x| x.unwrap().iter().map(String::from).collect()).collect();
        best(format!("{name}, writing texts"), data.len(), || {
            let mut w = csv::Writer::from_writer(vec![]);
            for row in &rows {
                w.write_record(row).unwrap();
            }
            w.into_inner().unwrap().len()
        });
    }
}
