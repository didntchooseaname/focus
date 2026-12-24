# focus.outlines

Reads the outline of a letter from the `glyf` table of a TrueType font. `focus.view.formula` cuts it into triangles for the screen, and `focus.md` writes it as a path of an SVG.

```blood
let parts = focus.outlines.knots_of(font, glyph, turn) { number => place_in_the_table(number) }
for knots in parts ?? [] {
    let (start, steps) = focus.outlines.steps_of(knots)
    for step in steps { match step { .Line(to) => .., .Curve(by, to) => .. } }
}
```

- `knots_of` follows the letters that are made of other letters, and turns and moves each of them. The caller knows where the letter `number` is in the font.
- `steps_of` puts back the points that the font leaves out between two others.
- The font is not trusted: every offset is checked, and a letter has at most 64 parts and 4,000 points. `None` says that the font is damaged there.
