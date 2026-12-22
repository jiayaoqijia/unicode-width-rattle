---
name: unicode-width-rattle
description: "Use unicode-width-rattle, the width of a character or a text on a terminal for Rattle, proved for every character and every text. Use when Rattle code (.rt files) has to line text up in columns, pad or cut a line to a width, draw a table or a progress bar, when porting Rust code that uses the `unicode-width` crate, or when a proof has to say how many columns a text takes."
license: GPL-3.0-only
---

# unicode-width-rattle

How many columns a character or a text takes on a terminal, as the Rust crate `unicode-width` 0.2.3 says, with its data
of Unicode 18.0.0 and its rules for emoji sequences, variation selectors and ligatures. The contracts are proved for
every character and every text, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `unicode-width-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/unicode-width-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "unicode_width_rattle")
   local_path_override(module_name = "unicode_width_rattle", path = "../unicode-width-rattle")
   ```

3. Add `"@unicode_width_rattle//unicode_width"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

'a'.width()                     // Some(1)
'界'.width()                    // Some(2)
'\n'.width()                    // None: a control character
'·'.width_cjk()                 // Some(2): ambiguous, and wide in an East Asian context
"👨\u{200D}👩\u{200D}👧".width()  // 2: one emoji sequence
"\r\n".width()                  // 1
```

- **`char::width` gives `Option<usize>`**: `None` for U+0000 to U+001F and U+007F to U+009F.
- **`str::width` gives `usize`** and counts a control character as 1, except that CR before LF counts 0.
- **The width of a text is not the sum of its characters'**: joiners, selectors, flags, keycaps and ligatures change it.
  Always measure the whole text.
- `UnicodeWidthStr` is on `&str` here, with `self`; `"text".width()` and `s.as_str().width()` work as in Rust.
- There is no `char_iter_width`. Build a `String` and measure it.

## Prove with it

`Rattle.unicode_width.specs` has the definitions, on the number of a character and the list of a text's characters:

| Word | Meaning |
|:--|:--|
| `char_width cjk c` | An `Option ℕ`: `none` for a control character, else the width from the table |
| `str_width cjk characters` | The width of a text: the crate's rules, read from its end |
| `kind c`, `answers c`, `lookup cjk c` | What the table gives a character; seldom needed |
| `step cjk c next`, `run_from` | One rule step, and the run over a list; for proofs about texts |

For a text, the contract speaks of `characters_of text.now` (from `Rattle.core.specs.Text.Characters`). After
`let w = text.width()`, the fact is `known.width.ensures.value : result ≡ specs.str_width false (text self)`, where
`text self` is `characters_of self.now`.

`Rattle.unicode_width.specs.Lemmas` has `kind_under` (every character is of one of the 39 kinds).

Don't let the proof checker unfold the ranges for an unknown character: it can't compute `kind` there, and the terms
get large. For a fixed text, `refl` works after `unfolding kind kind_ranges`, if the text is short.

[`example`](../../example) proves how many spaces pad a text to a number of columns, from the contract of `width` alone.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes a quarter of an hour or more on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
