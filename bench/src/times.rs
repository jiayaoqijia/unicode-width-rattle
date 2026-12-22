// Copyright 2026 The unicode-width-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the width of each character of a text, and of the whole text, for four kinds of text: ASCII, Latin with
// accents, Chinese with some ASCII, and emoji with their sequences. This file also compiles against the Rust crate
// `unicode-width`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const COUNT: usize = 200000;
const RUNS: usize = 41;

struct Random {
    state: u64,
}

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.state >> 32) * end as u64 >> 32) as u32
    }
}

// The pieces that a text of each kind is made of.
fn piece(kind: u32, random: &mut Random, text: &mut String) {
    let code = match kind {
        0 => 0x20 + random.below(0x5F),
        1 => {
            if random.below(4) == 0 { 0xC0 + random.below(0x140) } else { 0x61 + random.below(26) }
        }
        2 => {
            if random.below(5) == 0 { 0x20 + random.below(0x5F) } else { 0x4E00 + random.below(0x5000) }
        }
        _ => {
            let pick = random.below(6);
            if pick == 0 {
                text.push('\u{1F468}');
                text.push('\u{200D}');
                0x1F469
            } else if pick == 1 {
                text.push('\u{2764}');
                0xFE0F
            } else if pick == 2 {
                text.push(char::from_u32(0x1F1E6 + random.below(26)).unwrap_or('a'));
                0x1F1E6 + random.below(26)
            } else if pick == 3 {
                text.push('\u{1F44D}');
                0x1F3FB + random.below(5)
            } else {
                0x1F600 + random.below(0x50)
            }
        }
    };
    text.push(char::from_u32(code).unwrap_or(' '));
}

fn text_of(kind: u32) -> String {
    let mut random = Random { state: 20261223 };
    let mut text = String::new();
    while text.chars().count() < COUNT {
        piece(kind, &mut random, &mut text);
    }
    text
}

fn one(kind: u32, name: &str) {
    let text = text_of(kind);
    let count = text.chars().count() as u64;
    let (mut each, mut whole) = (u64::MAX, u64::MAX);
    let mut total = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        for ch in black_box(&text).chars() {
            black_box(ch.width());
        }
        each = each.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        total = black_box(black_box(text.as_str()).width());
        whole = whole.min(start.elapsed().as_nanos() as u64);
    }
    let (each, whole) = (each * 1000 / count, whole * 1000 / count);
    println!(
        "{:<8} char {}.{:03} ns a character, str {}.{:03} ns a character ({} columns)",
        name, each / 1000, each % 1000, whole / 1000, whole % 1000, total
    );
}

pub fn all() {
    one(0, "ascii");
    one(1, "latin");
    one(2, "chinese");
    one(3, "emoji");
}
