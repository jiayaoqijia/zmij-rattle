<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">zmij-rattle</h1>

<p align="center">
  <strong>The shortest text of a float, proved correct</strong> <br /> The Rust crate <a
  href="https://github.com/dtolnay/zmij"><code>zmij</code></a>, rewritten in <a
  href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen"
  alt="proofs: machine-checked" /></a> <img src="https://img.shields.io/badge/unsafe-1%20block%2C%20proved-brightgreen"
  alt="unsafe: 1 block, proved" /> <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img
  src="https://img.shields.io/badge/tested%20against%20zmij%201.0.23-669%2C072%20cases%20and%20all%20f32s-blue"
  alt="tested against zmij 1.0.23: 669,072 cases and all f32s" /></a> <a href="#security"><img
  src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img
  src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496"
  /></a> <a href="https://github.com/dtolnay/zmij"><img
  src="https://img.shields.io/badge/port%20of-zmij-dea584?logo=rust&amp;logoColor=white" alt="port of: zmij" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform:
  x86-64 Linux" /> <a href="#use-it-with-an-ai-model"><img
  src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included"
  /></a> <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white"
  alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Every `f64` has a decimal text that is read back as the same `f64`, and 17 digits are always enough for it, but often
too many. The shortest text is what `0.3` and `5e-324` are, and what JSON files are full of. To find it fast, a program
multiplies by a power of ten that is cut off at some bit, and then it has to know when the bits that are missing matter.
Here a proof shows that the text is right, for every `f64` and every `f32`.

```rust
let mut buffer = zmij::Buffer::new();
assert!(buffer.format(0.1 + 0.2) == "0.30000000000000004");
assert!(buffer.format(1e23) == "1e+23");
assert!(buffer.format(1.1f32) == "1.1");
assert!(buffer.format(f64::NEG_INFINITY) == "-inf");
```

| Claim | Basis |
|:--|:--|
| The shortest digits that are read back as the float | **Already proved in Rattle's own library**, for its `{}`. The fast way to them is new here, and has a proof of its own |
| Of two texts that are as short and as close, the one with the even digit, as in the Rust crate. The library takes the greater one | **Proved**, for every float |
| The whole text, with an exponent such as `e+23` where the Rust crate has one, with `.0`, a sign, `NaN` and `inf` | **Proved**, for every float |
| Reading this text by the rules of Rattle's `str::parse` gives the same float | **Proved**, for every finite float |
| The same texts as the Rust crate for each of the 2 ^ 32 `f32`s, and for 377,428 `f64`s | **Tested** |
| From 12% less time than the Rust crate to 55% more in ten [benchmarks](#benchmarks), and 2.5 and 6.4 times its time in two that need exact numbers. Less than half the time of Rattle's `{}` in both that compare the two | **Measured**, on one machine |

**Related work.** Rattle's standard library [prints
floats](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/str/print_float.rt)
with proofs that the digits are the shortest, that they are the closest of those, and that the text is read back as the
same float. This crate uses that library's [definition of the
digits](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/specs/Numbers/FloatDigits.antt),
with another rule for ties, and calls its code for the few floats that the fast way can't decide. `{}` has no exponent
and no `.0`, so it writes `1e300` as 301 digits. `{:e}` and `{:?}` have no contract there about their text.

## Features

- **`f64` and `f32`**, with the interface of the Rust crate: a `Buffer`, `format` and `format_finite`.
- **The same text as the Rust crate**, down to the tie between `1125899906842624.2` and `1125899906842624.3`.
- **No large numbers in the usual case.** One product of 64 by 128 bits decides. About one in a thousand random bit
  patterns needs more, and none of two million random floats from 0 to 1 did.
- **Every call ends**, and none panics or uses the heap.
- **One `unsafe` block**, which turns the bytes into a `str`. The build asks for a proof that they are valid UTF-8.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/zmij-rattle.git
cd zmij-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/zmij.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/zmij.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "zmij_rattle")
local_path_override(module_name = "zmij_rattle", path = "../zmij-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@zmij_rattle//zmij",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The definitions are exact: they
compare whole numbers, and round nothing. This is the heart of them, from [`zmij/specs/Lib.antt`](zmij/specs/Lib.antt)
and the file of Rattle's library that it uses:

```
-- These are halfway to the neighbors, in quarters of the last bit. A tie is read as the even one of two floats.
halfway_below m is_narrow = 4 * m - cond is_narrow 1 2
halfway_above m = 4 * m + 2

-- The least and the greatest number, with its last digit at this place, that lies between those points.
least_at place = (halfway_below m is_narrow * scale twos place + m % 2 + (unit - 1)) / unit
most_at place = (halfway_above m * scale twos place - m % 2) / unit

-- Of the numbers between those points, the nearest to the float. Of two that are as near, it is the even one, where
-- the library takes the greater: 1125899906842624.25 gives ...624.2 here, and ...624.3 there.
nearest_at place =
    max (least_at m is_narrow twos place)
      (min (most_at m is_narrow twos place) (closest (4 * m * scale twos place) unit))
```

The float is `m * 2 ^ twos / 2 ^ 1074`, and `scale` and `unit` turn quarters of its last bit into digits at a place. The
shortest digits are `nearest_at` at the first place that has a number between the two points.

```mermaid
flowchart LR
    src["<b>zmij/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>zmij/specs</b><br/>what the text of a float is"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>zmij/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `Buffer::format` | The result is `text` of the float's bits, as [`zmij/specs/Lib.antt`](zmij/specs/Lib.antt) defines it: `NaN`, `inf`, `-inf`, or the sign, the shortest digits, and the point or the exponent |
| `Buffer::format_finite` | The same for a finite float. For the others, it is the text of some number |

A reader shouldn't have to believe that a definition means "shortest". So these laws about it are proved too, for every
finite float above or below zero, in [`Shortest.antt`](zmij/specs/Lemmas/Shortest.antt) and
[`ReadsBack.antt`](zmij/specs/Lemmas/ReadsBack.antt):

| Law | Says |
|:--|:--|
| `reads_back` | By the rules of Rattle's `str::parse`, the text is that of this float, and of no other. This holds for zeros too |
| `fewest` | No other number between the two points halfway to the neighbors has fewer digits |
| `nearest` | Of the numbers there whose last digit is at the same place, these digits are the closest to the float |
| `even` | If another of those is as close, then the last digit is even |

[`example`](example) uses the first one. It prints an `f64`, parses the text with the standard library, and proves that
it gets the same `f64`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review. The laws above cover the digits. Where the point goes, and when there is an
  exponent, is in `is_plain`, `with_exponent` and `number_as`, and was written from the Rust crate's results.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,054 | 239 | 4,086 |

Of the code, 775 lines are tables. Of the proofs, 494 lines are copied from Rattle's own library, since another crate
can't cite them there. The largest parts are the error of the product, the sixteen digits that are made at once, and the
way from the text back to the float.

## Design

**Digits.** The powers of ten from 10 ^ -293 to 10 ^ 323 are in a table, with 128 bits of each. The proof computes every
row again, by a check that AnTT runs. So the product of the float with a power is too low by a known error, of less than
2 in its last bit. The float and the two points halfway to its neighbors are then known up to that error:

```mermaid
flowchart TD
    start["the float times a power of ten,<br/>as a whole number and a fraction"] --> whole{"is a whole number surely<br/>between the two points?"}
    whole -- "yes" --> short["<b>its digits</b><br/>without the zeros at the end"]
    whole -- "surely not" --> tenth{"is one tenth surely<br/>the closest?"}
    tenth -- "yes" --> long["<b>one more digit</b>"]
    whole -- "too close to tell,<br/>or a power of two" --> exact["<b>exact numbers</b><br/>the code of Rattle's library,<br/>and then the even digit at a tie"]
    tenth -- "too close to tell" --> exact
    classDef ask fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef slow fill:#fff3bf,stroke:#e67700,color:#1b1b1b
    class whole,tenth ask
    class short,long done
    class exact slow
```

So the proof doesn't claim that 128 bits are enough for every float. It shows that they are enough wherever the code
says so, and the rest goes to the library, which compares large numbers exactly. These are ties such as
1125899906842624.25, some large whole numbers, powers of two with many digits, and floats such as 1e23, which lies on
the very end of the interval. The Rust crate decides them in its fast way, so they take longer here.

**Text.** Sixteen digits are made at once in a 16-byte vector: the number is split into two halves, then four, eight and
sixteen, each time by a product instead of a division. Zeros at the end are counted with one comparison. The text is
written in pieces of 16 bytes, some of which reach past its end, so a `Buffer` has 48 bytes.

**Where an exponent starts.** An `f64` has one below 1e-5 and from 1e16 on, and an `f32` below 1e-6 and from 1e13 on.
These are the Rust crate's limits. The exponent has a sign and no zeros in front: `1e+16`, `5e-324`.

## API

| Part | Available |
|:--|:--|
| `Buffer` | `new`, `format`, `format_finite`, `Clone`, `Copy`, `Default` |
| `Float` | The trait of `f32` and `f64`, for functions that take either |

### What is missing

- The Rust crate seals the trait `Float`. Here another crate can implement it, if it proves the same of its texts.
- The Rust crate works without the standard library and on any processor. This one needs x86-64 with AVX2, as all of
  Rattle.

For a NaN or an infinity, the Rust crate's `format_finite` gives "some correctly formatted but unspecified numerical
value", and so does this one. It may be another value.

## Use it with an AI model

[`skills/zmij-rattle`](skills/zmij-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/zmij-rattle
/plugin install zmij-rattle@zmij-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/zmij-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a list of `f64`s as a JSON array, and prove that each of them is read back unchanged.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`zmij/src`](zmij/src) | The code, with its contracts, and the tables |
| [`zmij/specs`](zmij/specs) | What the text of a float is, and laws for callers |
| [`zmij/proofs`](zmij/proofs) | The proofs |
| [`example`](example) | A small program with two contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program writes these floats, and compares each text with that of the Rust crate 1.0.23:

| Cases | What is compared |
|--:|:--|
| 377,428 | An `f64`, by `format`, and by `format_finite` if it is finite |
| 291,644 | The same for an `f32` |
| 256 | Checksums, each over the texts of 2 ^ 24 `f32`s, so that every `f32` is in one of them |

The cases have every exponent, the least floats, both sides of each power of ten, ties, random bits, and numbers such as
prices and whole numbers. The [quickstart](#quickstart) has the commands for the first two rows. The checksums take
about ten minutes more:

```bash
(cd tests/oracle && cargo run --release -- ../vectors/all_f32.txt all)
bazel run //tests/vector_test -- $PWD/tests/vectors/all_f32.txt
```

<details>
<summary><b>Twenty-one planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a tie takes the greater digit
- every tie takes the lower digit
- the point below a power of two is as far away as the one above
- a subnormal `f64` gets the hidden bit
- a subnormal `f32` is taken to be half as large
- one entry in the table of places is wrong
- zeros are added to the digits without counting them
- the last zero is kept
- the factor that splits four digits into two and two is too small by 1
- a whole number has no `.0`
- 1e-5 gets an exponent
- negative exponents get a plus
- one exponent has a wrong digit
- `-0.0` loses its sign
- negative infinity loses its sign
- `format` writes a number for a NaN
- one power of ten in the table has a wrong last bit
- the least power of two with a hidden bit counts as narrow
- the product with the power of ten is taken as exact
- a float that may lie in the middle between two tenths is rounded without a further test
- an inner function writes the exponent 0 with a minus, though no caller asks for it

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was therefore
read against its contract too. The first sixteen give wrong results. For the last five, no float is known whose text
would change. There the build refuses a claim that it can't prove.

</details>

## Benchmarks

The lower the better. `Rust` is `zmij` 1.0.23, compiled by rustc 1.97 with LTO, and in the last column also with
`-C target-feature=+avx2`, since Rattle always uses AVX2. Each time is for one call of `format`.

| Floats | This crate | Rust, as it comes | Rust with AVX2 |
|:--|--:|--:|--:|
| `f64`, random bits | 36.0 ns | 24.0 ns | **23.5 ns** |
| `f32`, random bits | 39.9 ns | **25.7 ns** | **25.7 ns** |
| `f64`, random from 0 to 1 | 31.4 ns | 29.1 ns | **28.5 ns** |
| `f64`, amounts such as 12345.67 | 27.8 ns | 24.7 ns | **24.4 ns** |
| `f64`, whole numbers below 10000 | **26.6 ns** | 30.3 ns | 30.6 ns |
| `f32`, one decimal, such as 42.5 | 31.8 ns | **24.2 ns** | 24.8 ns |
| `0.3` | 26.8 ns | 26.6 ns | **26.2 ns** |
| `3.141592653589793` | 27.5 ns | 24.6 ns | **23.8 ns** |
| `5e-324` | 43.2 ns | 35.9 ns | **35.8 ns** |
| `1.7976931348623157e308` | 32.3 ns | 23.3 ns | **22.8 ns** |
| `1125899906842624.2`, a tie | 59.5 ns | 23.7 ns | **23.0 ns** |
| `1e23`, on the end of the interval | 150 ns | 23.3 ns | **22.9 ns** |

The same program also timed `{}` of the standard library, which is Rattle's on the left and Rust's on the right. It
writes the same digits without an exponent:

| Floats | This crate | Rattle's `{}` | Rust's `{}` |
|:--|--:|--:|--:|
| `f64`, random from 0 to 1 | **31.4 ns** | 63.8 ns | 130 ns |
| `f64`, amounts such as 12345.67 | **27.8 ns** | 68.3 ns | 133 ns |

These are the best of 12 runs, with the three programs in turn, on a shared cloud machine (Intel Xeon at 2.2 GHz), so
small differences mean little. Compared with Rust as it comes, this crate is faster for small whole numbers, and slower
in the other eleven rows: by up to 13% for `0.3`, pi, amounts and the floats from 0 to 1, and by 20% to 55% where the
text has an exponent and for `f32`s. The last two rows need exact numbers here, and take 2.5 and 6.4 times as long.

`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Why not `{}`?

It is proved as well, and needs no other crate. Take it if you want no exponent. This crate is for the text that the
Rust crate writes, and for speed.

### Why does 1125899906842624.25 end with 2 and not with 3?

Both `.2` and `.3` are read back as this float, and both are as close to it. The Rust crate takes the even digit, so
this one does too. Rattle's `{}` takes the greater one.

### Does every proof need the table to be right?

Yes, and the build checks that. It computes each of the 617 powers of ten with whole numbers of any size, and compares.
One wrong bit in a row is among the planted bugs.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `zmij` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //zmij:zmij.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/zmij-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

zmij-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface and the text follow the Rust crate [`zmij`](https://github.com/dtolnay/zmij) by David Tolnay, which is a
port of [Żmij](https://github.com/vitaut/zmij) by Victor Zverovich and is under the MIT license. Neither author has a
part in this port. Six files of proofs, and the definition of the shortest digits, are from Rattle's library by
Anthropic, under the Apache License 2.0. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
