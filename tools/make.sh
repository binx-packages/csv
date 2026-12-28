#!/bin/sh
# Makes the files of tests/data again, with Go and Rust.
set -eu
cd "$(dirname "$0")"
(cd go && go run . > ../../tests/data/go.jsonl)
(cd rust && cargo run -q --release > ../../tests/data/rust.jsonl)
