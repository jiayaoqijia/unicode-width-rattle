<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">unicode-width-rattle</h1>

<p align="center">
  <strong>How many columns a character or a text takes on a terminal, proved for every character</strong>
  <br />
  The Rust crate <a href="https://github.com/unicode-rs/unicode-width"><code>unicode-width</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20unicode--width%200.2.3-every%20character%20and%202M%20texts-blue" alt="tested against unicode-width 0.2.3: every character and 2M texts" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/unicode-rs/unicode-width"><img src="https://img.shields.io/badge/port%20of-unicode--width-dea584?logo=rust&amp;logoColor=white" alt="port of: unicode-width" /></a>
  <img src="https://img.shields.io/badge/Unicode-18.0.0-555555" alt="Unicode: 18.0.0" />
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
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

> [!NOTE]
> The free function `char_iter_width`, which takes any iterator of characters, is not ported. The two traits are.

A terminal puts text in a grid of columns. A Latin letter takes one, a Chinese character two, an accent none, and a
family of three people joined into one emoji takes two, not six. Tables, progress bars and editors need that count to
line text up. This library answers it as the Rust crate `unicode-width` 0.2.3 does, with the crate's data of Unicode
18.0.0 and all of its rules for emoji, variation selectors, regional indicators and a dozen ligatures. The proof
checker unpacks the tables for every character and compares them with a list of ranges, and the width of a text is
proved to be what the crate's rules, written out as a definition, say.

```rust
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

assert!('a'.width() == Some(1) && '界'.width() == Some(2) && '\u{301}'.width() == Some(0));
assert!('\n'.width() == None && '·'.width() == Some(1) && '·'.width_cjk() == Some(2));
assert!("e\u{301}".width() == 1 && "👨\u{200D}👩\u{200D}👧".width() == 2 && "🇺🇸".width() == 2);
assert!("1\u{FE0F}\u{20E3}".width() == 2 && "\u{2764}".width() == 1 && "\u{2764}\u{FE0F}".width() == 2);
```

| Claim | Basis |
|:--|:--|
| For every `char`, `width` and `width_cjk` give what the [definition](#formal-verification) says | **Proved**, with no exception |
| For every text, `width` and `width_cjk` give what the definition's rules, read from the end of the text, add up to | **Proved**, with no exception |
| The ranges are what the Rust crate's own lookups give each character | [**Generated**](#the-definition-is-data) from the crate, and not proved |
| The rules for texts are those of the crate's `width_in_generic` | **Read** against it rule by rule, and **tested** |
| All four give the same results as the Rust crate | **Tested**, for each of the 1,112,064 characters and for 2,000,000 texts |
| The width of a character takes 1 to 7 ns, as in the Rust crate | **Measured**, on one machine |

## Features

- **Proved for every character** against a list of 1,102 ranges, each with one of 39 kinds of answers.
- **The rules for texts, proved**: emoji presentation and text presentation selectors, zero width joiner sequences,
  keycaps, flags, tag sequences, the Arabic lam-alef ligature and the others of the crate, line feeds after carriage
  returns, and the East Asian context, where ambiguous characters are wide.
- **The interface of the Rust crate**: `UnicodeWidthChar` for `char`, and `UnicodeWidthStr`, here for `&str`.
- **No `unsafe`.** Each index into a table is proved to be in it.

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
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/unicode-width-rattle.git
cd unicode-width-rattle
bazel build //...
bazel run //example

# Write the Rust crate's widths for every character and for 2,000,000 texts, and compare them with the proved program's
cargo run --release --manifest-path tests/oracle/Cargo.toml -- $PWD/tests/vectors/all.txt
bazel run //tests/vector_test -- $PWD/tests/vectors/all.txt
```

The first build also checks the proofs of Rattle's standard library, which took about a quarter of an hour on 8 cores.
This library's own proofs take about a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "unicode_width_rattle")
local_path_override(module_name = "unicode_width_rattle", path = "../unicode-width-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@unicode_width_rattle//unicode_width",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`unicode_width/specs/Lib.antt`](unicode_width/specs/Lib.antt) and
[`Data.antt`](unicode_width/specs/Data.antt). A character is its number, and `∷` puts one item in front of a list:

```
value_in [] _ = 0
value_in ((from, to, value) ∷ rest) c = cond (leb from c && leb c to) value (value_in rest c)

kind_ranges = [ (0x000A, 0x000A, 19), (0x0023, 0x0023, 13), (0x002A, 0x002A, 13), (0x0030, 0x0039, 13), … ]   -- 1,102 ranges
answers_of = [
    0x00000040001, -- 0: 1, 0x0000; cjk 1, 0x0000
    0x00000000000, -- 1: 0, 0x0000; cjk 0, 0x0000
    …                                                                                     -- 39 kinds
]

kind = value_in kind_ranges
answers c = get_or answers_of (kind c) 0
lookup cjk c = cond cjk (answers c / 2 ^ 18 % 4, answers c / 2 ^ 20 % 2 ^ 16) (answers c % 4, answers c / 4 % 2 ^ 16)

char_width cjk c = cond (ltb c 0x7F) (cond (leb 0x20 c) (some 1) none) (cond (leb 0xA0 c) (some (lookup cjk c).0) none)

run_from _ [] state = state
run_from cjk (c ∷ rest) state =
    let after = run_from cjk rest state in
    let it = step cjk c after.1 in
      (added after.0 it.0, it.1)

str_width cjk characters = (run_from cjk characters (0, DEFAULT)).0
```

Each kind gives nine answers: the width and the state of the crate's `lookup_width`, the same of `lookup_width_cjk`,
and seven properties such as "starts an emoji presentation sequence". Each line of `answers_of` spells them out.

A text is read from its end, as the crate reads it. `step cjk c next` takes a character and the state that the
characters after it left, and gives what the character adds to the width, plus one, and the state for the character
before. The state says, for example, that a variation selector 16 or the rest of a flag follows. `step` and its five
parts, `after_emoji`, `selectors`, `variants`, `transparent` and `ligatures`, are each one rule of the crate's
`width_in_generic`, in its order: 41 cases for sequences, and the table's answer when none fits. The width of a text is
the sum, which wraps around at 2⁶⁴ as the crate's does.

```mermaid
flowchart LR
    src["<b>unicode_width/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>unicode_width/specs</b><br/>the ranges and the rules"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>unicode_width/proofs</b><br/>answers to the goals"] --> antt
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
| `c.width()`, `c.width_cjk()` | The result is `char_width false c` and `char_width true c`, for every `char` |
| `text.width()`, `text.width_cjk()` | The result is `str_width false` and `str_width true` of the characters of the text, for every text |

Each of the inner functions has a contract too: `kind`, `lookup` and each rule of `step` give what the definition's
part of the same name gives. Nothing panics, and every call ends.
[`unicode_width/specs/Lemmas.antt`](unicode_width/specs/Lemmas.antt) says that every character is of one of the 39
kinds. [`example`](example) lines texts up in a column, with a proof of how many spaces each needs.

### The definition is data

> [!IMPORTANT]
> Nothing can prove that the list of ranges is the right one, or that the rules are those that a terminal uses. If
> they are wrong, the proof is of the wrong thing, and the answers are wrong in the same way.

[`tools/dump.sh`](tools/dump.sh) builds the Rust crate's source with a function added that prints what its private
lookups give each character: the two widths, the two states and the seven properties. [`tools/generate.py`](tools/generate.py)
groups the characters by those nine answers and writes the ranges, the kinds and the tables of the code. The data is
thus the crate's, which its script made from Unicode 18.0.0. The rules of `step` were written from the crate's
`src/lookup.rs` and `src/width_info.rs`, and the vector test compares the whole program with the crate.

```bash
sh tools/dump.sh CRATE DUMP                       # what the crate's lookups give every character
python3 -I tools/generate.py DUMP --compare       # says whether the files here are what it would write
```

where `CRATE` is the folder of the crate's source, 0.2.3.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`unicode_width/src/lib.rt`](unicode_width/src/lib.rt), the rules in
  [`specs/Lib.antt`](unicode_width/specs/Lib.antt), and [the ranges](#the-definition-is-data).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| Tables and ranges | 568 | 284 | 8 |
| The rest | 377 | 299 | 609 |

The table check is that of [unicode_categories-rattle](https://github.com/jiayaoqijia/unicode_categories-rattle) and
[unicode-segmentation-rattle](https://github.com/jiayaoqijia/unicode-segmentation-rattle): a search tree of depth 11 over
the ranges, and a walk along the code's index, one block of 64 characters at a time. The 41 rules for sequences needed
no proof by hand: the code follows the definition's order, and the default tactic joins each case. What did need one is
the loop over a text from its end, which takes the last character off with each turn: about 90 lines, with a lemma that
reading a text that ends in `c` reads `c` first.

## Design

The Rust crate has a table of three levels for each of its lookups, and a few functions with ranges in code for the
seven properties. This port has one table of two levels, which gives a character's kind, and one number for each kind
that packs all nine answers:

```mermaid
flowchart LR
    ch["character"] --> where{"where is it?"}
    where -- "below U+40000, or U+E0000 to U+E0FFF" --> index["<b>index</b><br/>a block number for each 64 characters"]
    index --> rows["<b>rows</b><br/>a kind byte for each character of a block"]
    where -- "planes 15 and 16" --> co["private use, except the last two of a plane"]
    where -- "anywhere else" --> none["kind 0"]
    rows --> kind["kind"]
    co --> kind
    none --> kind
    kind --> answers["<b>answers</b><br/>two widths, two states, seven properties"]
    classDef look fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class index,rows look
    class answers done
```

Equal blocks are there only once, so 4,160 blocks of characters need 277 blocks of rows, 17,728 bytes. The width of a
text then runs the crate's rules from the last character to the first. A state of `DEFAULT` after a character, which
is the usual case, skips every rule but the table's.

## API

| Part | What it is |
|:--|:--|
| `trait UnicodeWidthChar`, for `char` | `width(self) -> Option<usize>` and `width_cjk(self) -> Option<usize>`: `None` for a control character |
| `trait UnicodeWidthStr`, for `&str` | `width(self) -> usize` and `width_cjk(self) -> usize` |

The `_cjk` methods treat the characters that Unicode calls ambiguous as wide, as East Asian texts want. In the Rust
crate they need the feature `cjk`, which it has by default. The crate has `UnicodeWidthStr` on `str` with `&self`;
here it is on `&str` with `self`, and a call such as `"text".width()` finds it in the same way.

### What is missing

- `char_iter_width` and `char_iter_width_cjk`, which take any iterator of characters from both ends.
- The crate's feature `no_std`, and other systems than x86-64 Linux.

## Use it with an AI model

[`skills/unicode-width-rattle`](skills/unicode-width-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/unicode-width-rattle
/plugin install unicode-width-rattle@unicode-width-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/unicode-width-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Print a table whose columns line up on a terminal, and prove that every row is as wide as the header.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`unicode_width/src`](unicode_width/src) | The code with its contracts, and the tables |
| [`unicode_width/specs`](unicode_width/specs) | The ranges, the kinds, the rules, and laws |
| [`unicode_width/proofs`](unicode_width/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes the Rust crate's widths for every character and for 2,000,000 texts |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares its own widths with them |
| [`tools`](tools) | Dumps what the crate gives each character, and writes the ranges and tables from that |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program gives four widths for each of the 1,112,064 characters (as a `char` and as a text of one, in both
contexts), and two for each of 2,000,000 texts of 1 to 10 characters. All are those of the Rust crate 0.2.3. The texts
are random but the same each time, and mostly made of the characters that the rules look at: joiners, selectors,
regional indicators, skin tones, tags, keycaps, and the letters of the ligatures. In 17,581 of them the width of the
text is not the sum of the widths of its characters, with a control character counted as 1. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Fifteen planted bugs that count, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

| Bug | Where | How the build refused it |
|---|---|---|
| The answers of kind 30, which is wide, make it narrow | `src/tables.rt` | an open goal: `result ≡ specs.answers c` |
| `kind` gives planes 15 and 16 kind 0 | `kind` | the proof gets kind 16 where the code gives 0 |
| `lookup` takes the East Asian state from bit 18 | `lookup` | an open goal: `result ≡ specs.lookup cjk c` |
| `property` reads the bit below | `property` | an open goal |
| `char_width` gives U+001F a width | `char_width` | an open goal: `result ≡ specs.char_width cjk c` |
| `step` gives an emoji after a joiner the width 2 | `step` | an open goal: `result ≡ specs.step cjk c next` |
| The Khmer coeng sign takes no column back | `ligatures` | an open goal, with `result = (1, 0)` |
| A pair of regional indicators leaves the wrong state | `ligatures` | an open goal, with `result = (2, 3)` |
| A zero width joiner sets the wrong bit | `transparent` | an open goal |
| The widths of quotation marks before a selector are swapped | `variants` | an open goal |
| A selector keeps the state where no ligature lets it | `selected` | an open goal |
| U+FE0D is taken for variation selector 15 | `selectors` | an open goal |
| A carriage return joins whatever follows | `after_emoji` | an open goal, with `result = (1, 0)` |
| The method `width_cjk` of `char` is narrow | the trait for `char` | an open goal: `result ≡ specs.char_width true (code self)` |
| The method `width` of `&str` is East Asian | the trait for `&str` | an open goal: `result ≡ specs.str_width false (text self)` |

One more was refused, but it isn't counted, since the refusal shows no value or goal that the bug makes false:
`str_width` adding one too many for each character (refused because a proof names a step that the bug removed).

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The width of each of 200,000 characters, one call each, and of the whole text in one call, for four kinds of text.
This is the time for one character, and the lower the better. `Rust` is `unicode-width` 0.2.3, compiled by rustc 1.97
with LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Text | Call | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| ASCII | `char::width` | 1.00 ns | **0.67 ns** | 1.32 ns |
| | `str::width` | 2.33 ns | **1.01 ns** | 1.55 ns |
| Latin with accents | `char::width` | **3.33 ns** | 3.83 ns | 3.99 ns |
| | `str::width` | 5.71 ns | 5.35 ns | **4.75 ns** |
| Chinese with ASCII | `char::width` | 7.21 ns | **5.77 ns** | 6.47 ns |
| | `str::width` | 14.39 ns | 8.34 ns | **8.02 ns** |
| Emoji sequences | `char::width` | **6.41 ns** | 9.27 ns | 6.59 ns |
| | `str::width` | 16.16 ns | 20.26 ns | **12.32 ns** |

These are the best of 3 runs of 41 each, on a shared cloud machine (Intel Xeon at 2.2 GHz) that other jobs used at the
same time. The width of a text is slower here for ASCII and Chinese, where the Rust crate's loop is tighter than the
proved one, which reads each character back from UTF-8 and runs the first tests of the rules for it. `bazel run //bench`
and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Which version of Unicode?

18.0.0, as the Rust crate 0.2.3 has it. [CONTRIBUTING.md](CONTRIBUTING.md) says what a move to a newer version of the
crate takes. The proof of the tables would not change, and the rules only if the crate's change.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `unicode-width` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src/lib.rt`, the rules in `specs/Lib.antt` and the data in `specs/Data.antt`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //unicode_width:unicode_width.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/unicode-width-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does, and so
does a wrong range or rule in the definition. [RustSec](https://rustsec.org) has no advisory for the Rust crate.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

unicode-width-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface, the rules and the data are those of [`unicode-width`](https://github.com/unicode-rs/unicode-width) by
kwantam, Manish Goregaokar and The Rust Project Developers, which is under the MIT or Apache-2.0 license, as you choose.
Its data is from the Unicode Character Database, copyright (c) Unicode, Inc., under the terms in
[`licenses/unicode-width`](licenses/unicode-width). Neither the authors of the crate nor Unicode has a part in this
port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
