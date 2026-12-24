# focus.view.drawing

Paints the diagrams of a note (the blocks of code named `mermaid`) with the toolkit, in the colors of the interface and with its fonts.

```blood
let look = focus.view.drawing.look_of(tokens)
let drawing = focus.view.drawing.draw(window, source, look, width)?
let size = focus.view.drawing.size_in(drawing, width)
focus.view.drawing.paint(mut v, drawing, ui.Rect { x, y, w: width, h: size.h })
```

- `draw` reads the source, measures its words with the fonts of the window and lays it out for a column of `width` points. It is the slow part: keep what it gives, and draw again when the source, the width or the look changes, since the colors are in the drawing. `focus.view.album` says a failure in words.
- `size_in` gives the size in a column. A drawing is made smaller to stay in it, and never larger.
- `paint` adds no node: it paints in the row, column or stack that is open, before its children. A drawing that is not as wide as `at` stands in the middle of it.
- `place_in` says where a part of the drawing is once it is painted. With the `rect` of a `DrawingLink`, it is the area to click on.

Shapes are rects and triangles, lines are thin bands, and words are the text of the toolkit, so nothing is an image and a drawing is sharp at any scale. The words of a drawing are measured one by one before the layout, because the layout cannot ask the window. A word that the window cannot measure takes the width of common letters.

## Time

On the machine of the measures, in a built program: the first drawing of a window takes 2 to 3.5 ms. After that a drawing of 30 shapes takes 0.2 to 0.3 ms to draw and less than 0.1 ms to paint.

## What differs from the Rust version

- A drawing is not turned into an SVG and then into pixels: it is sharp at any zoom, takes the colors of the theme, and shows its words with the font of the interface.
- Its links have a place, to click on.
- Letters that would be under 4.5 points are bars that say where the words are. The toolkit sets no text under 6 points, and the words of a wide drawing would cover each other.
- All the kinds of the slash menu are drawn, in the colors of the theme and with words that keep a contrast of 4.5.
