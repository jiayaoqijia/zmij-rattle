// Copyright 2026 The zmij-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the text of floats. This file also compiles against the Rust crate `zmij`, with which it compares: see
// README.md.

use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;
use zmij::{Buffer, Float};

const COUNT: usize = 10000;

// The best of 60 runs over the list, as the time for one float.
fn time<F: Float>(name: &str, list: &[F]) {
    let mut best = u64::MAX;
    let mut buffer = Buffer::new();
    for _ in 0..60 {
        let mut sum = 0;
        let start = Instant::now();
        for float in list {
            sum += buffer.format(black_box(*float)).len();
        }
        let nanos = start.elapsed().as_nanos() as u64;
        black_box(sum);
        if nanos < best {
            best = nanos;
        }
    }
    let tenths = best * 10 / list.len() as u64;
    println!("{:<48} {:>7}.{} ns", name, tenths / 10, tenths % 10);
}

// The same for `{}` of the standard library, which is Rattle's here and Rust's there.
fn time_library(name: &str, list: &[f64]) {
    let mut best = u64::MAX;
    let mut text = String::new();
    for _ in 0..60 {
        let mut sum = 0;
        let start = Instant::now();
        for float in list {
            text.clear();
            write!(text, "{}", black_box(*float)).unwrap();
            sum += text.len();
        }
        let nanos = start.elapsed().as_nanos() as u64;
        black_box(sum);
        if nanos < best {
            best = nanos;
        }
    }
    let tenths = best * 10 / list.len() as u64;
    println!("{:<48} {:>7}.{} ns", name, tenths / 10, tenths % 10);
}

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn one(name: &str, float: f64) {
    let mut list = Vec::new();
    for _ in 0..COUNT {
        list.push(float);
    }
    time(name, &list);
}

pub fn all() {
    let mut random = Random(88172645463325252);
    let (mut wide, mut narrow) = (Vec::new(), Vec::new());
    while wide.len() < COUNT || narrow.len() < COUNT {
        let bits = random.next();
        let (double, single) = (f64::from_bits(bits), f32::from_bits(bits as u32));
        if double.is_finite() {
            wide.push(double);
        }
        if single.is_finite() {
            narrow.push(single);
        }
    }
    time("f64, random bits", &wide);
    time("f32, random bits", &narrow);

    let (mut unit, mut cents, mut whole, mut short) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for i in 0..COUNT as u64 {
        unit.push((random.next() >> 11) as f64 / 9007199254740992.0);
        cents.push((random.next() % 10000000) as f64 / 100.0);
        whole.push(i as f64);
        short.push((random.next() % 1000) as f32 / 10.0);
    }
    time("f64, random from 0 to 1", &unit);
    time("f64, amounts such as 12345.67", &cents);
    time("f64, whole numbers below 10000", &whole);
    time("f32, one decimal, such as 42.5", &short);

    time_library("{} of the library, random from 0 to 1", &unit);
    time_library("{} of the library, amounts", &cents);

    one("0.3", 0.3);
    one("3.141592653589793", 3.141592653589793);
    one("5e-324", 5e-324);
    one("1.7976931348623157e308", 1.7976931348623157e308);
    one("1125899906842624.2, a tie", 1125899906842624.25);
    one("1e23, on the end of the interval", 1e23);
}
