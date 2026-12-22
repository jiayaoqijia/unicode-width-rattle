// Copyright 2026 The unicode-width-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares every width in it. The first
// lines of tests/oracle say what is in it.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

fn digit(width: Option<usize>) -> u8 {
    match width {
        Some(n) => b'0' + n as u8,
        None => b'-',
    }
}

// The number in hex at the start of the bytes, and how many digits it has.
fn hex(bytes: &[u8]) -> (usize, usize) {
    let mut value = 0;
    let mut i = 0;
    while i < bytes.len() && i < 16 {
        let d = bytes[i];
        let v = if d >= b'0' && d <= b'9' {
            (d - b'0') as usize
        } else if d >= b'a' && d <= b'f' {
            (d - b'a') as usize + 10
        } else {
            break;
        };
        value = value * 16 + v;
        i += 1;
    }
    (value, i)
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(error) => {
            println!("can't read {}: {}", path, error);
            std::process::exit(2);
        }
    };
    let mut at = 0;
    let (mut characters, mut failed) = (0, 0);
    for code in 0..0x110000 {
        let ch = match char::from_u32(code) {
            Some(ch) => ch,
            None => continue,
        };
        if at < data.len() && data[at] == b'\n' {
            at += 1;
        }
        if at + 4 > data.len() {
            println!("the file ends before U+{:04X}", code);
            std::process::exit(1);
        }
        let mut text = String::new();
        text.push(ch);
        let alone = text.as_str();
        let found = [digit(ch.width()), digit(ch.width_cjk()), digit(Some(alone.width())), digit(Some(alone.width_cjk()))];
        if found[0] != data[at] || found[1] != data[at + 1] || found[2] != data[at + 2] || found[3] != data[at + 3] {
            if failed < 20 {
                println!("U+{:04X}: {}{}{}{}, but the file has {}{}{}{}", code, found[0] as char, found[1] as char,
                    found[2] as char, found[3] as char, data[at] as char, data[at + 1] as char, data[at + 2] as char,
                    data[at + 3] as char);
            }
            failed += 1;
        }
        at += 4;
        characters += 1;
    }
    if at < data.len() && data[at] == b'\n' {
        at += 1;
    }
    let (mut texts, mut long) = (0, 0);
    while at < data.len() {
        let (width, n) = hex(&data[at..]);
        at += n + 1;
        let (width_cjk, n) = hex(&data[at..]);
        at += n;
        let mut text = String::new();
        while at < data.len() && data[at] == b' ' {
            let (code, n) = hex(&data[at + 1..]);
            at += n + 1;
            match char::from_u32(code as u32) {
                Some(ch) => text.push(ch),
                None => {
                    println!("the file has a text with {:x}, which is no character", code);
                    std::process::exit(1);
                }
            }
        }
        at += 1;
        let (got, got_cjk) = (text.as_str().width(), text.as_str().width_cjk());
        if got != width || got_cjk != width_cjk {
            if failed < 20 {
                println!("{:?}: {} and {}, but the file has {} and {}", text, got, got_cjk, width, width_cjk);
            }
            failed += 1;
        }
        let mut each = 0;
        for c in text.chars() {
            each += match c.width() {
                Some(n) => n,
                None => 1,
            };
        }
        if got != each {
            long += 1;
        }
        texts += 1;
    }
    println!("{} characters, 4 widths each", characters);
    println!("{} texts of 1 to 10 characters, 2 widths each; in {} of them the width is not the sum of the widths of its characters", texts, long);
    println!("{} differ from the Rust crate", failed);
    if failed > 0 {
        std::process::exit(1);
    }
}
