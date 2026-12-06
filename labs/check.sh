#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/software-holds.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
python3 holds.py >"$tmp/python.txt"
rustc --edition=2021 -D warnings holds.rs -o "$tmp/holds"
"$tmp/holds" >"$tmp/rust.txt"
diff -u "$tmp/python.txt" "$tmp/rust.txt"
cat "$tmp/python.txt"
