// Copyright 2026 The zmij-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What a crate `zmij` answers in each kind of case. This file compiles against this crate and against the Rust crate.

use zmij::{Buffer, Float};

// `format_finite` gives some number for a NaN or an infinity, and it isn't said which.
fn texts<F: Float>(float: F, is_finite: bool) -> String {
    let mut buffer = Buffer::new();
    let mut out = String::from(buffer.format(float));
    if is_finite {
        out.push(' ');
        out.push_str(buffer.format_finite(float));
    }
    out
}

// A checksum of the texts of 2 ^ 24 floats, FNV-1a with a zero after each.
fn checksum(first: u32) -> String {
    let mut buffer = Buffer::new();
    let mut sum: u64 = 0xcbf29ce484222325;
    for i in 0..1 << 24 {
        for byte in buffer.format(f32::from_bits(first | i)).as_bytes() {
            sum = (sum ^ *byte as u64).wrapping_mul(0x100000001b3);
        }
        sum = sum.wrapping_mul(0x100000001b3);
    }
    format!("{}", sum)
}

/// The kinds are:
///
/// - `d`: the texts of the f64 with these bits
/// - `f`: the texts of the f32 with these bits
/// - `s`: a checksum of the texts of all f32s whose first 8 bits are this number
pub fn answer(kind: u8, number: u64) -> String {
    match kind {
        b'd' => texts(f64::from_bits(number), f64::from_bits(number).is_finite()),
        b'f' => texts(f32::from_bits(number as u32), f32::from_bits(number as u32).is_finite()),
        _ => checksum((number as u32) << 24),
    }
}
