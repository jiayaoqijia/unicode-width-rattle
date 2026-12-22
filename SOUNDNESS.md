# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The width of a character gives exactly what the definition says.** That holds for every `char`, for `width` and
`width_cjk` of the trait `UnicodeWidthChar`. The contracts are in [`unicode_width/src/lib.rt`](unicode_width/src/lib.rt),
and the definition is in [`unicode_width/specs/Lib.antt`](unicode_width/specs/Lib.antt), with the ranges and the
answers of each kind in [`unicode_width/specs/Data.antt`](unicode_width/specs/Data.antt).

**The width of a text gives exactly what the definition's rules add up to**, read from the end of the text, for every
text and both contexts: `width` and `width_cjk` of `UnicodeWidthStr`.

**Every character is of one of the 39 kinds.** That is in [`unicode_width/specs/Lemmas.antt`](unicode_width/specs/Lemmas.antt).

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the ranges what the Rust crate gives? | They are made from what the crate's own lookups give each character, by [`tools/dump.sh`](tools/dump.sh) and [`tools/generate.py`](tools/generate.py), and the vector test compares every character |
| Are the rules for texts those of the crate? | They were written from its `src/lookup.rs` and `src/width_info.rs`, in its order, and the vector test compares 2,000,000 texts |
| Is the width what a given terminal shows? | Nothing. Terminals differ, and the crate's rules are one choice |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | Yes, on the characters |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The data and the rules.** They are the definition, and nothing proves them. If one is wrong, then the proof is of
  the wrong thing.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want. The four public
  ones have one line each, and each names a definition.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The planted bugs were built with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
