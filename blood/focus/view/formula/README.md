# focus.view.formula

Sets the formulas of a note, written in TeX, and paints them with the toolkit.

```blood
let face = focus.view.formula.MathFace.read(bytes)?                  // once, when the first formula shows
let labels = focus.tex.Labels.from_note(text)                          // or .new(), when no formula names another
let formula = focus.view.formula.lay(face, tex, 16.0, .Inline, labels)?   // or .Display, alone on its line
let size = focus.view.formula.size_of(formula)                       // w, ascent, descent
focus.view.formula.paint(mut v, tokens.ink, formula, ui.canvas.Pt { x, y: baseline })
```

- `lay` is the slow part: keep what it gives. It has no color, so a change of theme needs only `paint`.
- `at` is the start of the baseline, the line that the letters of the text stand on too. `ascent` is the room over it and `descent` the room under it.
- `paint` takes a scale, for a place that is narrower than the formula, and adds no node: it paints in the row, column or stack that is open, before its children.
- A formula that cannot be set fails with the byte of the mistake, `Error.piece` gives the command or the letter there, and `focus.view.album` says it in words. Show the source then: nothing is left out of a formula in silence.

`focus.tex` reads the TeX, with the commands that `math.tex` does not know, and `math.tex` places the letters. This package gives it the measures of the font (`letters.blood`), draws the arrows that the typesetter does not stretch (`stretches.blood`), and cuts the outlines of the letters, which `focus.outlines` reads, into triangles (`outlines.blood`, `triangles.blood`), since the toolkit draws no letter by its number in the font. The triangles are sharp at any scale. The corners of an outline are cut one after the other, and an outline that touches itself, where this leaves a wrong surface, is cut into flat bands: all the 6,760 letters of the font have the surface of their outline.

## The font

`assets/fonts/STIXTwoMath-Regular.ttf`, which the caller reads. Any OpenType font with a `MATH` table and TrueType outlines does.

| | |
|---|---|
| Release | tag `v2.13b171` of https://github.com/stipub/stixfonts |
| Address | https://raw.githubusercontent.com/stipub/stixfonts/v2.13b171/fonts/static_ttf/STIXTwoMath-Regular.ttf |
| Size | 1,518,116 bytes |
| SHA-256 | `49b22767985171bce579307b21d98f4d35012fa39e316acc4ffcab8644dfb69b` |
| License | SIL Open Font License 1.1, `assets/fonts/STIXTwoMath-LICENSE.txt` |

The file is not trusted: every offset is checked, and a letter has at most 64 parts, 4,000 points and 3,000 corners. A damaged font is refused, or lacks a letter.

## Time

On the machine of the measures, in a built program: `MathFace.read` takes 1.3 to 11 ms, the longest the first time. A formula takes 0.15 to 0.55 ms to lay out and up to 0.2 ms to paint, with 260 to 1,120 triangles.

## What differs from the Rust version

- Formulas are drawn. The Rust version shows their source.
- What is refused is what `focus.tex` says: the definitions of new commands, above all.
- A character that the font does not have, as those of Chinese, makes the formula refused. So its source is read, and not a row of boxes.
