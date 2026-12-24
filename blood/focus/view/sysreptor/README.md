# focus.view.sysreptor

The card that exports an engagement for SysReptor: the author, whether the secrets are hidden, whether the
credentials are in it, then what the archive holds and what it does not. `focus.exporting` does the work.

```blood
for wish in p.open(folder, ExportOptions { author, secrets }) { .. }    // from the settings of the engagements
for news in exporter.news() { for wish in p.hear(news, m) { .. } }
for wish in p.update(msg) { .. }
over(mut v, t, m, p)                                                    // last in the root
```

- `panel.blood`: `Panel`, `Msg`, `Wish`. `words.blood`: the summary in the language of the reader.
- `view.blood`: the card, which covers the window and keeps the keyboard. `card_place` is for `Wish.Attend`.

## What differs from the Rust version

- What an export says of itself is in the language of the reader, and tells what to do in SysReptor. It was a
  text in English.
- What the reader can correct (an image that is missing, a note that cannot be read, a weakness or a vector
  that SysReptor does not know) comes first, apart from what is never exported.
- Buttons show the archive in its folder, and copy the whole summary for a note.
- Each time the card opens, the choices are those of the settings again: secrets shown once are not shown
  the next time by mistake.
- An export that ends once the card is closed is told in a message. Nothing told of it.
- All of it is done with the keyboard: Enter exports, Tab goes through the choices, Escape closes.
