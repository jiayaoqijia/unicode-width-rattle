#!/bin/sh
# Copyright 2026 The unicode-width-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
#
# tools/dump.sh CRATE OUT: copies the source of the Rust crate unicode-width 0.2.3 from the folder CRATE, adds the
# function in tools/dump.rs to it, and writes to OUT what the crate's private lookups give for every character.
# tools/generate.py reads that file.
set -e
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
cp -r "$here/dump" "$work/dump"
cp -r "$1" "$work/dump/crate"
sed -i.orig -e 's/^#!\[no_std\]$//' "$work/dump/crate/src/lib.rs"
cat "$here/dump.rs" >> "$work/dump/crate/src/lib.rs"
cargo run --release --quiet --manifest-path "$work/dump/Cargo.toml" > "$2"
rm -rf "$work"
