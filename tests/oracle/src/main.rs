// Copyright 2026 The unicode-width-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the widths of the Rust crate `unicode-width` 0.2.3, for the vector test.
//!
//! It takes the path of the file, and creates the folder if need be. The file has two parts.
//!
//! First, four bytes for each of the 1,112,064 characters, in the order of the code points: its width as a `char`,
//! the same in an East Asian context (a digit, or `-` for `None`), and the width of the text that is just the
//! character, in the two contexts. A line break follows each 64 characters.
//!
//! Then one line for each of `TEXTS` texts: the width of the text, the same in an East Asian context, and its
//! characters, all in hex and apart by one space. The texts are made at random, but the same each time, mostly of
//! the characters that the crate's rules for sequences look at.

use std::fmt::Write;
use std::path::Path;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const TEXTS: usize = 2_000_000;

/// The characters that the crate's rules name, and the blocks of the scripts and emoji around them.
const RANGES: &[(u32, u32)] = &[
    (0x0A, 0x0A), (0x0D, 0x0D), (0x20, 0x7E), (0xA0, 0xFF), (0x0300, 0x036F), (0x0590, 0x05FF), (0x0600, 0x06FF),
    (0x0750, 0x077F), (0x08A0, 0x08FF), (0x1100, 0x11FF), (0x1780, 0x17FF), (0x1A00, 0x1A1F), (0x200B, 0x200F),
    (0x2018, 0x201D), (0x20D0, 0x20FF), (0x2100, 0x21FF), (0x2300, 0x23FF), (0x2600, 0x27BF), (0x2B00, 0x2BFF),
    (0x2D30, 0x2D7F), (0x3000, 0x303F), (0x3040, 0x30FF), (0x4E00, 0x4E3F), (0xA4D0, 0xA4FF), (0xAC00, 0xAC3F),
    (0xFE00, 0xFE0F), (0xFE20, 0xFE2F), (0xFF00, 0xFF60), (0x10C00, 0x10C4F), (0x16D40, 0x16D7F),
    (0x1F000, 0x1F0FF), (0x1F1E6, 0x1F1FF), (0x1F300, 0x1F64F), (0x1F680, 0x1F6FF), (0x1F900, 0x1FAFF),
    (0xE0020, 0xE007F), (0xE0100, 0xE01EF),
];

/// The characters that the rules look at most, which the texts take more often.
const OFTEN: &[u32] = &[
    0x200D, 0xFE0F, 0xFE0E, 0xFE00, 0xFE01, 0xFE02, 0x20E3, 0x0338, 0x20E5, 0x3C, 0x3D, 0x3E, 0x23, 0x2A, 0x30, 0x39,
    0x1F1E6, 0x1F1FA, 0x1F1F8, 0x1F3FB, 0x1F3FF, 0x1F3F4, 0xE007F, 0xE0067, 0xE0062, 0xE0031, 0x05D0, 0x05DC,
    0x0627, 0x0644, 0x0623, 0x17D2, 0x1780, 0x1A15, 0x1A17, 0x1A19, 0x2D31, 0x2D6F, 0x2D7F, 0x2D65, 0xA4F8, 0xA4FB,
    0xA4D0, 0x10C32, 0x10C03, 0x16D63, 0x16D67, 0x16D68, 0x16D69, 0x16D6A, 0x0A, 0x0D, 0x2018, 0x201D, 0x1F468,
    0x1F469, 0x1F466, 0x2764, 0x1F3F3, 0x26A7, 0x1F308, 0x261D, 0x270C, 0x00A9, 0x2122, 0x1F600, 0x1F44D,
];

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn character(&mut self) -> char {
        loop {
            let code = match self.below(10) {
                0..=3 => OFTEN[self.below(OFTEN.len() as u64) as usize],
                4..=8 => {
                    let (first, last) = RANGES[self.below(RANGES.len() as u64) as usize];
                    first + self.below((last - first + 1) as u64) as u32
                }
                _ => self.below(0x110000) as u32,
            };
            if let Some(c) = char::from_u32(code) {
                return c;
            }
        }
    }
}

fn digit(width: Option<usize>) -> char {
    match width {
        Some(n) => char::from_digit(n as u32, 10).expect("a width below 10"),
        None => '-',
    }
}

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("name the file to write");
        std::process::exit(2);
    };
    let mut out = String::new();
    let mut buffer = [0u8; 4];
    for (i, c) in ('\0'..=char::MAX).enumerate() {
        if i > 0 && i % 64 == 0 {
            out.push('\n');
        }
        let alone: &str = c.encode_utf8(&mut buffer);
        out.push(digit(c.width()));
        out.push(digit(c.width_cjk()));
        out.push(digit(Some(alone.width())));
        out.push(digit(Some(alone.width_cjk())));
    }
    out.push('\n');
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    for _ in 0..TEXTS {
        let count = 1 + random.below(10) as usize;
        let text: String = (0..count).map(|_| random.character()).collect();
        write!(out, "{:x} {:x}", text.width(), text.width_cjk()).unwrap();
        for c in text.chars() {
            write!(out, " {:x}", c as u32).unwrap();
        }
        out.push('\n');
    }
    let path = Path::new(&path);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).expect("can't create the folder");
    }
    std::fs::write(path, out).expect("can't write the file");
}
