// Copyright 2026 The zmij-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `zmij` 1.0.23.
//! `tests/vector_test/src/answers.rs` says which kinds of cases there are.

#[path = "../../vector_test/src/answers.rs"]
mod answers;

use std::io::Write;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: u64) -> u64 {
        (self.next() >> 11) % limit
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("name the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut case = |kind: u8, number: u64| {
        writeln!(out, "{}\t{}\t{}", kind as char, number, answers::answer(kind, number)).unwrap();
    };

    // With a second argument, only the checksums of all f32s, which take some minutes.
    if args.next().is_some() {
        for block in 0..256 {
            case(b's', block);
        }
        return;
    }

    let mut random = Random(88172645463325252);

    // Every exponent, with the fractions at both ends and in the middle, and either sign
    for field in 0..2048u64 {
        for fraction in [0, 1, 2, 1 << 51, (1 << 52) - 2, (1 << 52) - 1] {
            case(b'd', field << 52 | fraction);
            case(b'd', 1 << 63 | field << 52 | fraction);
        }
    }
    for field in 0..256u64 {
        for fraction in [0, 1, 2, 3, 1 << 22, (1 << 23) - 2, (1 << 23) - 1] {
            case(b'f', field << 23 | fraction);
            case(b'f', 1 << 31 | field << 23 | fraction);
        }
    }

    // The least floats
    for bits in 0..5000 {
        case(b'd', bits);
        case(b'f', bits);
    }

    // Random bits
    for _ in 0..200000 {
        case(b'd', random.next());
        case(b'f', random.next() >> 32);
    }

    // Short decimals at every power of ten, and the floats beside them
    for power in -324..=308 {
        for digits in ["1", "2", "3", "5", "9", "1.5", "9.5", "1.25", "9.999"] {
            let bits = format!("{digits}e{power}").parse::<f64>().unwrap().to_bits();
            for near in [bits.saturating_sub(1), bits, bits + 1] {
                case(b'd', near);
            }
        }
        for count in 1..=17 {
            let digits = 1 + random.below(10u64.pow(count) - 1);
            case(b'd', format!("{digits}e{power}").parse::<f64>().unwrap().to_bits());
        }
    }
    for power in -46..=38 {
        for digits in ["1", "2", "3", "5", "9", "1.5", "9.5", "1.25", "9.999"] {
            let bits = format!("{digits}e{power}").parse::<f32>().unwrap().to_bits() as u64;
            for near in [bits.saturating_sub(1), bits, bits + 1] {
                case(b'f', near);
            }
        }
        for count in 1..=9 {
            let digits = 1 + random.below(10u64.pow(count) - 1);
            case(b'f', format!("{digits}e{power}").parse::<f32>().unwrap().to_bits() as u64);
        }
    }

    // Halves, quarters and eighths, where two numbers can be as near, and whole numbers that are as large
    for _ in 0..40000 {
        let shift = 48 + random.below(8);
        let eighths = random.next() >> (64 - 53);
        case(b'd', (eighths as f64 * (shift as f64 - 53.0).exp2()).to_bits());
        let shift = 18 + random.below(9);
        let eighths = random.next() >> (64 - 24);
        case(b'f', (eighths as f32 * (shift as f32 - 24.0).exp2()).to_bits() as u64);
    }

    // Numbers as programs have them
    for i in 0..20000u64 {
        case(b'd', (i as f64).to_bits());
        case(b'f', (i as f32).to_bits() as u64);
        case(b'd', (random.below(100000000) as f64 / 100.0).to_bits());
        case(b'f', (random.below(100000) as f32 / 100.0).to_bits() as u64);
        case(b'd', (random.below(1 << 53) as f64 / (1u64 << 53) as f64).to_bits());
        case(b'd', (i as f64 / 1e7).to_bits());
    }
}
