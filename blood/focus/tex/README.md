# focus.tex

Reads the formulas of a note, written in TeX, for the page and for what is exported. `math.tex` does it for most commands; this package adds those that a course uses and that `math.tex` refuses.

```blood
let labels = focus.tex.Labels.from_note(text)            // the numbers that \ref and \eqref name
let doc = focus.tex.read(tex, labels)?                 // a tree of math.tex
let piece = focus.tex.piece_at(tex, e.at)              // the command where a mistake is
```

## What it adds

- Divisions: `\over`, `\choose`, `\atop`, `\brack`, `\brace`.
- Arrows as wide as what they go with: `\overrightarrow`, `\underleftarrow`, `\overleftrightarrow`, `\xleftrightarrow`, `\xmapsto`, `\xRightarrow`, `\xrightleftharpoons`, `\overbracket`, `\overparen` and the like.
- Bras and kets: `\bra`, `\ket`, `\braket`, `\ketbra`, `\Bra`, `\Ket`, `\Braket`, and `\set`, `\Set`.
- Reactions: `\ce`, with subscripts, charges, isotopes, states, bonds, amounts, the arrows with words over and under them, `v` and `^`.
- Diagrams: `CD`. Its arrows take the width of their words.
- Tables: `rcases`, `drcases`, `dcases`, the small matrices, `subarray`, `equation`, `gather`, `alignat`, `multline`, `eqnarray`, with their stars.
- Numbers: `\tag`, `\label`, `\ref`, `\eqref`. A label has the number of the `\tag` of its row, and `???` stands for one that no row of the note has.
- The commands that a note defines, with `\newcommand`, `\renewcommand`, `\providecommand`, `\def` and `\DeclareMathOperator`, in any of its formulas and for all of them. The last definition wins, and one in a formula wins there. `math.tex` writes them out (`expand_macros`), and `macros.blood` finds them.
- The 196 signs of amssymb and others that `math.tex` does not name, `\mathop`, `\mathrel` and the like, `\limits` after them, every arrow after `\left` and `\big`, and the old `\rm`, `\bf`, `\it`.

## How

The source is written again with the words that `math.tex` knows (`write.blood`, `chemistry.blood`, `diagram.blood`, and the tables of `words.blood` and `symbols.blood`), then parsed. What has no words there is written as a mark, a color that is wholly transparent, and `settle_marks` changes the tree where the marks are. Only those of the arrows are left in the tree: `arrow_of` tells them, and who draws or writes the tree has to do it. A mistake is told at its byte in the source of the note.

A formula has at most 16,384 bytes, 64 groups inside each other, and 65,536 bytes once written again. A note has at most 4,096 labels.

## What it does not do

- A command that is not known is refused. So is a definition with a default argument (`\newcommand{\a}[1][x]{..}`), or a `\def` with other signs than `#1#2` between its name and its body.
- A number stands after the formula and not at the edge of the page, and nothing is numbered without a `\tag`.
- `\ce` reads the common part of mhchem: no `\pu`, no kerning, no arrow of two halves of different lengths.
- A color of the note that is wholly transparent, with a red of 1 to 8, can be taken for a mark: nothing would show there anyway.
