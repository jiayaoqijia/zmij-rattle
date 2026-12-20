// Copyright 2026 The zmij-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Compares the answers of this crate with those in the file named on the command line, which tests/oracle wrote.
// A line has the kind of the case, a number, and the answer of the Rust crate, with a tab between them.

mod answers;

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut at = 0;
    while at < data.len() {
        let kind = data[at];
        let mut number = 0;
        at += 2;
        while data[at] != b'\t' {
            number = number * 10 + (data[at] - b'0') as u64;
            at += 1;
        }
        let from = at + 1;
        while data[at] != b'\n' {
            at += 1;
        }
        let answer = answers::answer(kind, number);
        if answer.as_bytes() == &data[from..at] {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("wrong: {} {} gives {}", kind as char, number, answer);
            }
        }
        at += 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
