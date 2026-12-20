# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The text of a float.** `Buffer::format` gives the text that [`zmij/specs/Lib.antt`](zmij/specs/Lib.antt) defines, for
every `f64` and `f32`. That is `NaN`, `inf` or `-inf`, or a sign and a number with a point or an exponent.
`Buffer::format_finite` gives the same text for a finite float, and the text of some number for the others.

**What the digits are.** These laws about the definition are proved too. "Between" means between the points halfway to
the two neighbors, and such a point counts if the float's significand is even, since a reader then rounds to this float:

| Theorem | Says |
|:--|:--|
| `reads_back` in [`ReadsBack.antt`](zmij/specs/Lemmas/ReadsBack.antt) | The text of a finite float, by the rules of Rattle's `str::parse` in `FloatText.antt`, is this float. It holds for 0 and -0 |
| `digits_shortest` in [`Shortest.antt`](zmij/specs/Lemmas/Shortest.antt) | For a finite float that isn't 0: the digits lie between, no other number that does has fewer digits or ends at an earlier place, none that ends at the same place is closer, and if another is as close, then these digits are even |

**No call panics, and each one ends.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is one `unsafe` block, which turns bytes into a `str`. The build asks for a proof that they are valid UTF-8.
- No crate calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does it behave as the Rust crate does? | The same texts for all 2 ^ 32 `f32`s and for 377,428 `f64`s. The contracts say nothing of the crate |
| Are 128 bits of a power of ten enough for every float? | No such claim. Where they are not surely enough, the code compares exact numbers |
| Which number does `format_finite` write for a NaN or an infinity? | Nothing. The contract says that it is the text of a number |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** The digits are defined in Rattle's library, in `specs/Numbers/FloatDigits.antt`, and in
  `zmij/specs/Lib.antt`, which has another rule for ties. The laws above say what they mean. The place of the point, and
  when there is an exponent, follow the Rust crate, since no standard says it. `reads_back` shows that the text still
  has the right value.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library, such as
  the ones for vectors of 16 bytes and for the exact digits of a float.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
