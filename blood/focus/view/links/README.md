# `focus.view.links`

The links of the note that shows, on the right of the window: the notes that link to it, those that name it without a link, where its own links lead, and those that lead nowhere. It follows the rule of `focus/view/README.md`.

## Using it

1. `Panel.show(note, title)` when another note shows, `write_with(style, folder)` with the settings of the links and the folder of new notes, and `resize(size, density)`.
2. When the panel is in sight and `is_stale()`, grant what `ask()` wishes. `vault_changed()` makes it stale.
3. `panel` draws it in its place, and `over` draws its menu, last in the root of the window.
4. Grant each `Wish`:

| Wish | What the window does |
|---|---|
| `Around(note)` | `focus.linking.Linking.around`, then `wait_for_around(number)`; the answer goes to `take_around` |
| `Mentions(note)` | `focus.linking.Linking.mentions`, then `wait_for_mentions(number)`; the answer goes to `take_mentions` |
| `Open(opening)` | shows the note, at the line |
| `OpenFile(path)`, `OpenAddress(address)` | opens them as a click on the link in the note does |
| `Act(act)` | `Order.Act`; a `Create`, a `LinkWords` or a `PointLinks`, of which `focus.view.mending.told` says what came |
| `Copy(text)` | the clipboard |
| `Attend(spot)` | the keyboard, at `Spot.id` |

## Files

- `panel.blood`: the state, the messages, the wishes.
- `rows.blood`: what shows, row by row, and where the keyboard stays when it changes.
- `deeds.blood`: the keys and the menu.
- `view.blood`: the drawing.

## What differs from the Rust version

- A note is listed once, with each of its lines that has a link under it, and not once for each link. The link is marked in its line, and the marks of Markdown are gone.
- A line opens the note at that line, a mention too. Ctrl with Enter or a click, and the middle button, open a new tab.
- The mentions of a note, or all of them, become links at once. This can be undone from the message that says it is done.
- A mention becomes a link that is written as the settings say, and that leads to the note whatever its name has in it. In a table, its bar does not end the cell.
- Files and addresses are among the links of the note, and can be opened. Each is listed once, with how many links lead to it. The links to a part of the note itself are not listed.
- A link to a title that is not in its note any more is marked.
- The broken links have a part of their own, with the notes of a near name that they can lead to, and the note that they ask for, which can be made there.
- Each part and each note folds. The keyboard goes everywhere, stays where it was when the vault changes, and the letters that are typed go to a title.
- The folder is said when two notes have the same title.
- An empty part says how to fill it.
- The graph around the note is not in this panel: the window may draw it above.
