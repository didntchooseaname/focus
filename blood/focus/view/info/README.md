# `focus.view.info`

What is known of the note that shows, on the right of the window: its path, its date, its size, its words, its versions, its tags and its properties. It follows the rule of `focus/view/README.md`.

## Using it

1. `Panel.show(note)` when another note shows, and `resize(size, density)`.
2. When the panel is in sight and `is_stale()`, `look(snapshot, messages)` reads the note, and wishes for what takes longer. `vault_changed()` makes it stale; say it too when the language changes.
3. `panel` draws it.
4. Grant each `Wish`:

| Wish | What the window does |
|---|---|
| `Count(note)` | `focus.versions.Versions.list`, then `wait_for(number)`; the answer goes to `take_shelf` |
| `Versions(note)` | shows the versions of the note |
| `Search(tag)` | looks for the notes that have the tag |
| `Copy(text)` | the clipboard |
| `Attend(spot)` | the keyboard, at `Spot.id` |

## Files

- `facts.blood`: what there is to say, line by line.
- `panel.blood`: the state, the messages, the wishes, the keyboard.
- `view.blood`: the drawing.

## What differs from the Rust version

- The time that the note takes to read, how many of its tasks are done, and how many versions it has, which a click shows. Copies in conflict are told apart.
- The tags are there, and a click looks for the notes that have one.
- The path can be copied by its button, and any line with Ctrl C. A click on a property copies its value.
- The items of a list have a line each.
- The keyboard goes through the lines, and stays on its own when the note changes.
