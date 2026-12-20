---
name: zmij-rattle
description: "Use zmij-rattle, the shortest decimal text of an f64 or f32 with a proof, for Rattle: `0.3`, `1e+23`, `5e-324`, as the Rust crate `zmij` writes them. Use when Rattle code (.rt files) turns floats into text, such as for JSON or CSV, when porting Rust code that uses the `zmij` or `ryu` crate, or when a proof needs that the text of a float reads back as the same float."
license: GPL-3.0-only
---

# zmij-rattle

The shortest text that reads back as the same float, with an exponent for large and small ones. The contracts are
proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `zmij-rattle`. If there is none, clone `https://github.com/jiayaoqijia/zmij-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "zmij_rattle")
   local_path_override(module_name = "zmij_rattle", path = "../zmij-rattle")
   ```

3. Add `"@zmij_rattle//zmij"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and proofs. Copy from it, since every build of the library
checks it.

## Call it

```rattle
let mut buffer = zmij::Buffer::new();
assert!(buffer.format(12.5) == "12.5");
assert!(buffer.format(100.0) == "100.0");
assert!(buffer.format(1e16) == "1e+16");
assert!(buffer.format(0.000001) == "1e-6");
assert!(buffer.format(-0.0) == "-0.0");
assert!(buffer.format(f64::NAN) == "NaN");
```

- **The text lies in the buffer**, so use it or copy it before the next call. One buffer does for any number of calls.
- **`1.1f32` and `1.1f32 as f64` have different texts**, `1.1` and `1.100000023841858`. Pass the type that you have.
- **JSON has no `NaN` or `inf`.** Test `is_finite` first, and then `format_finite` saves a test.
- **An exponent starts** below 1e-5 and at 1e16 for an `f64`, and below 1e-6 and at 1e13 for an `f32`. A whole number
  without an exponent ends in `.0`.
- **`{}` of the standard library** has the shortest digits too, proved, but no exponent and no `.0`.

## Prove with it

`Rattle.zmij.specs` has the definitions. A contract sees the text as a list of bytes, and a float by its bits.

| Word | Meaning |
|:--|:--|
| `text format bits` | The text. `format` is `binary64` or `binary32` |
| `is_finite format bits` | Whether the bits are those of a finite float, as a `Bool` |
| `digits_of format bits` | The shortest digits as a number, and the place of the last one. The ones have the place 309 |

| After | The fact is |
|:--|:--|
| `let it = buffer.format(x)` for an `f64` | `known.format-it.ensures.value : it.now ≡ text binary64 (to_bits x)`, with `to_bits` from `Rattle.core.specs.Numbers.F64` |
| The same for an `f32` | `it.now ≡ text binary32 (of_f32 x)`, with `of_f32` from `Rattle.core.specs.Numbers.Bits` |
| `let it = buffer.format_finite(x)` | `known.format_finite-it.ensures.finite`, which needs `is_finite … ≡ true`, and gives the same |

`text` is shut, so that a proof doesn't compute with it by accident. The laws are in `Rattle.zmij.specs.Lemmas`:

| Lemma | Says |
|:--|:--|
| `ReadsBack.reads_back format x fits finite` | `float_of format (text format (to_bits format x)) ≡ some x`, where `float_of` is what `str::parse` follows. `known.ranges.x.0` is `fits` for an argument `x` |
| `Shortest.digits_shortest format bits finite some` | The digits are the fewest, the closest of those, and even at a tie, as a record with a field for each |

[`example/src/main.rt`](../../example/src/main.rt) writes a row of floats and proves its text. Its `read_again` parses
the text of a float, and proves that the result is the same float.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
