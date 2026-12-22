// Copyright 2026 The unicode-width-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Prints, for each character, what the private lookups of the Rust crate unicode-width give. `tools/dump.sh` adds the
//! function that this calls to a copy of the crate.

fn main() {
    print!("{}", unicode_width::dump_for_rattle());
}
