# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `zmij`

By David Tolnay, under the [MIT](licenses/zmij/LICENSE-MIT) license. It is a port of
[Żmij](https://github.com/vitaut/zmij) by Victor Zverovich, which is under the same license.

| Files | Follow |
|:--|:--|
| `zmij/src/lib.rt` | The interface of version 1.0.23, in its `src/lib.rs`: the names, the signatures and what each function does |
| `zmij/specs/Lib.antt` | The text that it writes: which floats have an exponent, how that looks, and which digit a tie takes |
| `zmij/src/digits.rt`, `zmij/src/text.rt` | Two of its ideas: one product with a power of ten decides, and the digits are made and written 16 at a time. The code is new |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Rattle's library

Copyright 2026 Anthropic PBC, under [Apache-2.0](licenses/rattle/LICENSE).

| Files | From `rattle/library/core` |
|:--|:--|
| `Closest.antt`, `Patterns.antt`, `Proportions.antt`, `Rounding.antt` and `Tens.antt` in `zmij/specs/Lemmas/Library` | The files of these names in `proofs/Numbers/Floats`. Only the module names in the imports are changed |
| `zmij/specs/Lemmas/Library/Reading.antt` | Parts of `Digits.antt`, `Fewest.antt` and `ReadsBack.antt` there. Some lemmas are now public, and the imports are new |

Each of these files keeps its header. `zmij/specs/Lemmas/ReadsBack.antt` is new, and its last step follows
`ReadsBack.antt`. The definitions in `specs/Numbers/FloatDigits.antt` are used by name, without a copy.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
