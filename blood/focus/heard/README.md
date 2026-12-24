# focus.heard

What a screen reader hears of a note, whatever the system: no bus here, no window.

- `piece.blood`: a `Passage` is what stands between two places where a note is cut, such as a paragraph or a list. Its
  pieces are in the order they are read, each inside the one that holds it, with what it is (`Kind`), its level, its
  name, its words and its place. A `Spot` is a place in the words of a piece, in bytes.
- `words.blood`: `Words` is a text with the bytes where its lines start, the marks on it (bold, a link) and the boxes of
  its lines. `around` finds the letter, the word, the sentence, the line or the paragraph at a place, and `box` where it
  shows.

`focus.page` makes the passages (`Page.heard`) and `focus.atspi` tells them.

## Choices

- Readers count letters and the page counts bytes: `letter_at` and `byte_at` go from one to the other.
- A word goes with the spaces after it, as in the other programs of Linux: the readers cut them off.
- A letter with its accents is one letter for the caret and several for a reader, which asks for each code point.
