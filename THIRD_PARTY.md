# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `unicode-width`

By kwantam, Manish Goregaokar and The Rust Project Developers, under the [MIT](licenses/unicode-width/LICENSE-MIT) or
[Apache-2.0](licenses/unicode-width/LICENSE-APACHE) license, as you choose; its notice is in
[`licenses/unicode-width/COPYRIGHT`](licenses/unicode-width/COPYRIGHT). Its data is from Unicode, as the next section
says.

| Files | Follow |
|:--|:--|
| `unicode_width/src/lib.rt` | The interface of version 0.2.3, in its `src/lib.rs`, and the rules of its `src/lookup.rs` and `src/width_info.rs`, with the names of its states. The code is new |
| `unicode_width/specs/Lib.antt` | The same rules and states, written as a definition |
| `unicode_width/specs/Data.antt` | What the crate's generated lookups in `src/gen` give each character, written in another form |
| `unicode_width/src/tables.rt` | The same data, packed in another way |
| `tools/dump.rs`, `tools/dump.sh` | Add a function to a copy of the crate's source, which prints that data. The code is new |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it.

## The Unicode Character Database

Copyright (c) 1991-2025 Unicode, Inc. The crate's data is made from the files of Unicode 18.0.0, such as
`EastAsianWidth.txt` and `emoji-data.txt`. [`licenses/unicode-width/LICENSE-UNICODE`](licenses/unicode-width/LICENSE-UNICODE)
has Unicode's license for its data files.

| Files | Have |
|:--|:--|
| `unicode_width/specs/Data.antt` | The widths and properties of Unicode 18.0.0, as the crate has them |
| `unicode_width/src/tables.rt` | The same data, packed |

The data came by way of the Rust crate, and no file of Unicode is in this repository. A program that contains the
tables contains that data. Unicode and the Unicode Logo are registered trademarks of Unicode, Inc.

## unicode-segmentation-rattle and unicode-normalization-rattle

`unicode_width/specs/Laws/Trees.antt` and `unicode_width/specs/Laws/Table.antt` are from
[unicode-segmentation-rattle](https://github.com/jiayaoqijia/unicode-segmentation-rattle), whose first part of
`Trees.antt` came from [unicode-normalization-rattle](https://github.com/jiayaoqijia/unicode-normalization-rattle), by
way of [unicode_categories-rattle](https://github.com/jiayaoqijia/unicode_categories-rattle), which changed `Table.antt`
to stop below U+F0000. All are under the GPL-3.0, like this repository. The way that `tools/generate.py` packs the
tables follows theirs.

## The random numbers of the benchmark

`bench/src/times.rs`, from [unicode-ident-rattle](https://github.com/jiayaoqijia/unicode-ident-rattle), has a linear
congruential generator with the multiplier and the increment that Donald Knuth gives for MMIX. `tests/oracle` has a
xorshift generator of George Marsaglia.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
