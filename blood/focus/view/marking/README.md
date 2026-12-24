# focus.view.marking

The bar over what is selected in a note: the kind of the block, the marks of the words, a link, the assistant, and a note
made of the selection. The setting `selection_bar` turns it off.

```blood
bar.follow(page, tab, .On)                       // after each `settle` of the page: the assistant can be asked, or not
bar.hide()                                       // something covers the page
match bar.hear(event.kind, event.mods, dir) { .. } // before the page gets the event
bar.enter()                                      // the keys go to its first button at the next `follow`
focus.view.marking.over(mut v, t, texts, bar, { tool => keys_of(tool) }, { on => .Bar(on) })
```

- `bar.blood`: where it stands, what can be pressed and what the keys do. `view.blood`: how it is drawn, and the names and the
  icons of the kinds of blocks (`KINDS`, `kind_name`, `kind_icon`) for the menu that the window opens on `Tool.Kind`.
- It stands over the first line that is selected, else under the last one, inside the page. When both would cover the text or
  leave the page, it does not show. In a page narrower than the bar, it stays inside the window.
- It does not show while the pointer still selects, in a note that is only read, nor on a picture that is taken.
- A letter or Escape sends it away until something else is selected.
- A press takes the keyboard from the page before its message comes, and the message is lost when the bar is gone by then: keep
  the bar for a moment after the page lost the keyboard, and give it back. A press beside the buttons, or on one that is grey,
  comes as None for that.
- With the keys on it, Left, Right, Tab, Home and End go from one button to the next that can be used, as they are seen from
  either side. Enter and Space press it, Down opens the kinds, and Escape gives the keys back to the text. The keyboard never
  leaves the page, so that a mark pressed after another needs no way back.
- What it says of the selection is read again only when the selection or the note is another one. Without a selection,
  `follow` asks the page one thing and `over` draws nothing.

## What differs from the Rust version

- The keys can go in the bar: only the mouse did.
- The kind of the block is an icon with its name in the tooltip, so that the bar is as wide in every language.
- What cannot be done is grey in its place: the marks in a code, the kind in a table.
- It stays away while words are looked for, and once what is selected is gone it comes back even for the same words.
