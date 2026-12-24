# `focus.view.broken`

Every broken link of the vault, at the bottom of the window, by what it asks for: the note that most links ask for comes first. It follows the rule of `focus/view/README.md`.

## Using it

1. `Panel.write_in(folder, templates)` with the folder of new notes and the one of the templates, whose links are left out, then `resize(height, density)`.
2. When the panel is in sight and `is_stale()`, grant what `ask()` wishes. `vault_changed()` makes it stale, and `vault_replaced()` forgets what shows.
3. `panel` draws it in its place, and `over` draws its menu, last in the root of the window.
4. Grant each `Wish`:

| Wish | What the window does |
|---|---|
| `Broken { without }` | `focus.linking.Linking.broken`, then `wait_for(number)`; the answer goes to `take` |
| `Open(opening)` | shows the note, at the line |
| `Act(act)` | `Order.Act`; a `Create` or a `PointLinks`, of which `focus.view.mending.told` says what came |
| `Copy(text)` | the clipboard |
| `Attend(spot)` | the keyboard, at `Spot.id` |

## Files

- `panel.blood`: the state, the messages, the wishes.
- `deeds.blood`: the keys and the menu.
- `view.blood`: the drawing.

## What differs from the Rust version

- The links are listed by what they ask for and not by note, the most wanted first: one act mends all those that ask for the same thing.
- They can lead to a note, or a file, of a near name. This can be undone from the message that says it is done.
- A field looks for a link or for a note that has one, and so does what is typed on the rows.
- A click on a link that is asked for once opens its note at the line. With more places, it shows them.
- A name with a dot in it, such as `10.10.11.5` or `dc01.corp.local`, is that of a note, which can be made.
- The keyboard stays where it was when the vault changes, and what can be done is in a menu too.
