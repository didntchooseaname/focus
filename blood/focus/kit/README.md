# `focus.kit`

The colors, the type, the lengths, the icons and the controls that every view of Focus is made of. `tools/gallery` shows them in a window: `gallery dark`, `gallery light`.

## Colors

`Mode.tokens()` has them all, and no other file writes a color by its numbers.

- **Words** take `ink`, `ink_body`, `ink_2`, `ink_3`, `ok`, `warn`, `danger` or a color of code. Each of them is at a contrast of 4.5 at least on every ground, from `bg` to `card_3`, so that a row keeps its words readable under the pointer.
- **Signs** and what cannot be used take `ink_4`, at 3. The edge of a box to check or to write in is a sign: nothing else tells that it is there. `line` and `line_2` only separate.
- **Series** (`series`, `SERIES`) are for what is told apart by its color. They are far enough from each other, and from the gray of the rest, for those who do not see red, green or blue as others do.
- **What is seen through** is mixed as light by the window: a bright color on a dark ground covers it much more than its numbers say. `sel` counts with it.

`contrast_tests` and `series_tests` hold all of this. A new color is written there first.

## A choice between a few words

`segments` stands on its own; `choices` has its name written next to it, and arrows. In a panel that gets narrow, `segments_in` and `choices_in` are given the room: the words come closer, then take as many lines as they need. No word is cut.

`scroll` is a column that scrolls, with a bar over its edge that follows and can be dragged: the toolkit moves it (`View.thumb_of`), so that a frame that only scrolls draws nothing again. `scrollbar` is for a list whose owner knows how far it is, like a page or `ui.VList`.

## The tabs of a panel

`strip` draws them, and `strip_in` when the panel can get narrow: it is given the room. A tab whose face is `Label` shows its word as long as those of the whole strip have room, and then all of them show their icons, with the word and the shortcut in the tooltip. A word stands on one line, and is cut at its end where there is no icon to stand for it.

## The keyboard

What Tab reaches shows that it has the keyboard: the toolkit draws a ring in the box of any control that does not say otherwise, so a new one cannot forget it. `select` and the fields show it by their edge. `keyboard_tests` walks with Tab over every control, in both themes, and fails on one that shows nothing: a new control is added there.

What a key does already is no stop: `clear_button`, which Escape stands for, and the end of a `note_tab`. A bar of tabs is one stop, the tab that shows; the arrows, Home and End go through it, and the owner gives the keyboard to `note_tab_id`.

## What changed against the Rust version

- Tab reaches a bar of tabs once and not twice for each tab, and passes by the cross of a field.

- Words that could be missed (`ink_3`) and the green, the orange and the red of the light theme are darker or brighter, to be read everywhere; counts and hints are no longer in the ink of what is disabled.
- The edges of the fields and of the boxes to check are seen in both themes, and so is the thumb of a scroll bar.
- A slider, with the arrows, Page Up, Page Down, Home and End.
- Choices that fold in a narrow panel.
- Several letters typed in a menu find a row, with its accents or without: `corr` is for "Correct". A space goes on with a name that has one there, and chooses the row otherwise.
- What opens over the window fades in and out, and a tab slides to its place.
- Tabs whose words have no room show their icons. Words used to break in two there, in Arabic above all.
