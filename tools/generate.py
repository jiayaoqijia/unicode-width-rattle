# Copyright 2026 The unicode-width-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Makes the data of the definition, and the tables of the code, from what the Rust crate unicode-width 0.2.3 gives.

    sh tools/dump.sh CRATE DUMP                    writes, from the crate's source, what its private lookups give
    python3 -I tools/generate.py DUMP              writes the three files that are named below
    python3 -I tools/generate.py DUMP --compare    writes nothing, and says whether they are what it would write

Each line of DUMP is one character: its number in hex, then the width and the state that the crate's `lookup_width`
gives it, the same of `lookup_width_cjk`, and a number whose bits are the seven properties of PROPERTIES.

The characters that give the same nine answers are one kind. There are a few dozen kinds, and the definition has the
kind of each range of characters and a table of what each kind gives. It writes
  unicode_width/specs/Data.antt      the kind of each range, and the answers of each kind
  unicode_width/proofs/Evens.antt    which blocks of the code's table have one kind throughout
  unicode_width/src/tables.rt        the tables that the code reads

The proof checker compares the last two with the first, so nothing rests on this program but the data itself: that
specs/Data.antt has what the crate gives.
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent / "unicode_width"
# The characters that the tables have. Planes 15 and 16 are left to the code, and all others are of kind 0.
COVERED = [(0, 0x40000), (0xE0000, 0xE1000)]
BLOCK = 64
WIDTH = 120

# The properties, in the order of their bits in the dump, with the name of each in the definition and in the code.
PROPERTIES = [
    ("joining_group_lam", "LAM"),
    ("ligature_transparent", "LIGATURE_TRANSPARENT"),
    ("starts_emoji_presentation_seq", "EMOJI_PRESENTATION_SEQ"),
    ("starts_non_ideographic_text_presentation_seq", "TEXT_PRESENTATION_SEQ"),
    ("emoji_modifier_base", "EMOJI_MODIFIER_BASE"),
    ("transparent_zero_width", "TRANSPARENT_ZERO_WIDTH"),
    ("solidus_transparent", "SOLIDUS_TRANSPARENT"),
]


def read(path):
    """The answers of each character, and of the characters that aren't one, the surrogates, those of kind 0."""
    answers = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        code, *rest = line.split()
        answers[int(code, 16)] = tuple(int(it) for it in rest)
    if len(answers) != 0x110000 - 0x800:
        sys.exit("the dump doesn't have every character")
    return answers


def kinds_of(answers):
    """The kinds, the first that of a character outside the tables, and the kind of every number below U+110000."""
    plain = answers[0x40000]
    private = answers[0xF0000]
    found = [plain] + sorted(set(answers.values()) - {plain})
    number = {kind: i for i, kind in enumerate(found)}
    values = [0] * 0x110000
    for code, kind in answers.items():
        values[code] = number[kind]
    for c in range(0x110000):
        if any(first <= c < end for first, end in COVERED) or 0xD800 <= c < 0xE000:
            continue
        expected = number[private] if c >= 0xF0000 and c % 0x10000 < 0xFFFE else 0
        if values[c] != expected:
            sys.exit(f"U+{c:04X} is outside the tables, and the code would give it the wrong kind")
    return found, values, number[private]


def ranges(values):
    found = []
    for c, value in enumerate(values):
        if value == 0:
            continue
        if found and found[-1][1] == c - 1 and found[-1][2] == value:
            found[-1] = (found[-1][0], c, value)
        else:
            found.append((c, c, value))
    return found


def pack(rows):
    """The number of each block of 64 characters, the blocks, and the rows of the blocks that have just one.

    Blocks 0 and 1 are ASCII. Those with the same row throughout are next, the first all zeros, and then all others.
    """
    found = [rows[start:start + BLOCK] for first, end in COVERED for start in range(first, end, BLOCK)]
    even = [0] + sorted({block[0] for block in found if len(set(block)) == 1} - {0})
    blocks = [found[0], found[1]] + [[row] * BLOCK for row in even]
    number = {tuple(block): i for i, block in enumerate(blocks)}
    index = []
    for block in found:
        if tuple(block) not in number:
            number[tuple(block)] = len(blocks)
            blocks.append(block)
        index.append(number[tuple(block)])
    return index, [row for block in blocks for row in block], even


# ---- Writing


def lines(items, indent="    "):
    out, line = [], indent[:-1]
    for i, item in enumerate(items):
        item = " " + item + ("," if i + 1 < len(items) else "")
        if len(line + item) > WIDTH:
            out.append(line)
            line = indent[:-1]
        line += item
    return "\n".join(out + [line])


HEAD = """{c} Copyright 2026 The unicode-width-rattle Authors
{c} SPDX-License-Identifier: GPL-3.0-only{data}

"""


def eights(rows):
    """Eight rows in each number, the first in its lowest byte. A proof can't see a table of more than 10,000 numbers."""
    return [sum(row << 8 * i for i, row in enumerate(rows[at:at + 8])) for at in range(0, len(rows), 8)]


def depth(count):
    d = 0
    while (1 << d) - 1 < count:
        d += 1
    return d


def antt_list(name, kind, items, note):
    return f"-- {note}\nabbrev pub {name} : List {kind}\n{name} = [\n{lines(items)}\n  ]\n\n"


def rattle_list(name, kind, items, note):
    return f"/// {note}\npub(crate) static {name}: [{kind}; {len(items)}] = [\n{lines(items)}\n];\n\n"


def packed(kind):
    width, info, cjk_width, cjk_info, props = kind
    assert width < 4 and cjk_width < 4 and info < 1 << 16 and cjk_info < 1 << 16 and props < 1 << 7
    return width | info << 2 | cjk_width << 18 | cjk_info << 20 | props << 36


def make(dump):
    answers = read(dump)
    kinds, values, private = kinds_of(answers)
    found = ranges(values)
    index, rows, even = pack(values)
    data = HEAD.format(c="--", data=" AND (MIT OR Apache-2.0) AND Unicode-3.0")
    data += ("-- By `tools/generate.py`, from what the private lookups of the Rust crate unicode-width 0.2.3 give each\n"
             "-- character. The crate made its tables from the data of Unicode 18.0.0. Each range of characters has a kind,\n"
             "-- and each kind gives nine answers, in the list below. A character in no range is of kind 0.\n\n")
    data += "from Prim.Native.Nat use ℕ\nfrom std.List use List, [], ◌∷◌\n\n"
    data += f"-- The kind of planes 15 and 16, which are for private use, except the last two characters of each.\n"
    data += f"abbrev pub private_kind : ℕ\nprivate_kind = {private}\n\n"
    data += ("-- What each kind gives, as one number: the width that `lookup_width` gives in its bits 0 and 1, the state\n"
             "-- that it gives in bits 2 to 17, the same of `lookup_width_cjk` in bits 18 and 19 and bits 20 to 35, and the\n"
             "-- seven properties in bits 36 to 42, in the order of `Lib.antt`. Each line says it plainly.\n")
    data += "abbrev pub answers_of : List ℕ\nanswers_of = [\n"
    rows_ = []
    for i, k in enumerate(kinds):
        names = [name for column, (name, _) in enumerate(PROPERTIES) if k[4] >> column & 1]
        rows_.append(f"    0x{packed(k):011X}{',' if i + 1 < len(kinds) else ' '} -- {i}: {k[0]}, 0x{k[1]:04X}; cjk {k[2]}, 0x{k[3]:04X}"
                     + ("; " + ", ".join(names) if names else ""))
    data += "\n".join(rows_) + "\n  ]\n\n"
    data += f"-- The ranges, in order: first character, last character, kind. A tree for them has depth {depth(len(found))}.\n"
    data += "unfoldable pub kind_ranges : List (ℕ × ℕ × ℕ)\nkind_ranges = [\n"
    data += lines([f"(0x{a:04X}, 0x{b:04X}, {v})" for a, b, v in found]) + "\n  ]\n"
    evens = HEAD.format(c="--", data="")
    evens += "-- By `tools/generate.py`. The kinds of the blocks 2 and on of the code's table, which have one throughout.\n\n"
    evens += "from Prim.Native.Nat use ℕ\nfrom std.List use List, [], ◌∷◌\n\n"
    evens += f"abbrev pub even_rows : List ℕ\neven_rows = [\n{lines([str(it) for it in even])}\n  ]\n\n"
    evens += f"abbrev pub blocks : ℕ\nblocks = {len(rows) // BLOCK}\n"
    code = HEAD.format(c="//", data=" AND (MIT OR Apache-2.0) AND Unicode-3.0")
    code += ("//! The tables, by `tools/generate.py` from what the Rust crate unicode-width 0.2.3 gives. The proof checker\n"
             "//! compares them with the definition.\n\n")
    code += f"/// The kind of planes 15 and 16, except the last two characters of each.\npub(crate) const PRIVATE: u8 = {private};\n\n"
    code += ("/// For each block of 64 characters below U+40000, and then from U+E0000 on and below U+E1000: where its 64\n"
             "/// kinds start in `ROWS`, in blocks.\n")
    code += f"pub(crate) static INDEX: [u16; {len(index)}] = [\n{lines([str(it) for it in index])}\n];\n\n"
    code += "/// The kind of each character of each block, eight in a number, the first in its lowest byte.\n"
    code += f"pub(crate) static ROWS: [u64; {len(rows) // 8}] = [\n{lines([f'0x{it:016X}' for it in eights(rows)])}\n];\n\n"
    code += rattle_list("ANSWERS", "u64", [f"0x{packed(k):011X}" for k in kinds],
                        "What each kind gives, as `specs/Data.antt` packs it.")
    code = code.rstrip() + "\n"
    return {
        ROOT / "specs" / "Data.antt": data.rstrip() + "\n",
        ROOT / "proofs" / "Evens.antt": evens,
        ROOT / "src" / "tables.rt": code,
    }, found, kinds, len(rows)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    files, found, kinds, rows = make(pathlib.Path(sys.argv[1]))
    if "--compare" in sys.argv:
        stale = [str(path) for path, text in files.items() if path.read_text(encoding="utf-8") != text]
        print("\n".join(stale) if stale else "all files are as this program writes them")
        sys.exit(1 if stale else 0)
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print(f"{len(found)} ranges, {len(kinds)} kinds, {rows // BLOCK} blocks of rows")


if __name__ == "__main__":
    main()
