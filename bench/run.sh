#!/bin/sh
# The same work with this package, Go and Rust: three runs each, taking turns,
# the best of each kept. Needs Go, Rust and python3, and 100 MB of disk.
# BINX=another-binx ./run.sh builds with another compiler.
set -eu
cd "$(dirname "$0")"

binx=${BINX:-binx}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

$binx build speed.bx -o "$dir/speed" >/dev/null
$binx build --unchecked speed.bx -o "$dir/tuned" >/dev/null
(cd go && go build -o "$dir/go" .)
(cd rust && nice cargo build --release --quiet --target-dir "${CARGO_TARGET_DIR:-$dir/target}")
rust=${CARGO_TARGET_DIR:-$dir/target}/release/speed
python3 data.py "$dir"

uptime
for turn in 1 2 3; do
  nice "$dir/speed" "$dir" | sed 's/^/csv|/' >> "$dir/all.txt"
  nice "$dir/tuned" "$dir" | sed 's/^/csv (tuned)|/' >> "$dir/all.txt"
  nice "$dir/go" "$dir" | sed 's/^/Go|/' >> "$dir/all.txt"
  nice "$rust" "$dir" | sed 's/^/Rust|/' >> "$dir/all.txt"
done
uptime

python3 - "$dir/all.txt" <<'P'
import re, sys
best = {}
for line in open(sys.argv[1]):
    who, rest = line.split("|", 1)
    what, speed = re.match(r"(.*?)\s+(\d+) MB/s", rest).groups()
    best[what, who] = max(int(speed), best.get((what, who), 0))
names = list(dict.fromkeys(w for _, w in best))
print("| MB/s | " + " | ".join(names) + " |")
print("|---" * (len(names) + 1) + "|")
for what in dict.fromkeys(w for w, _ in best):
    print(f"| {what} | " + " | ".join(f"{best[what, n]:,}" if (what, n) in best else "-" for n in names) + " |")
P
