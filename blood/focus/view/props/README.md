# focus.view.props

The properties of a note, written by their type in the place of their YAML. It follows the rule of `focus/view/README.md`.

- `typed.blood`: what is typed for a property, in a note or in a table of notes, and the value that it writes.
- `panel.blood`: what shows of the properties, and how much room they take above the text. `lay.blood`: where their
  values go in it.
- `update.blood`: the keys and the pointer on a row. `field.blood`: the field that is open. `offers.blood`: what is offered
  in it. `menus.blood`: the menu of a property.
- `view.blood`: how they are drawn.

## Using it

1. `Panel.new()` for each page that shows a note, then `arrange(kinds, first, today)` before it is settled: what the
   properties hold in the vault, the day that weeks begin with, and the day that it is.
2. `settle(page, handle, m)` in the place of `Page.settle`, after each input.
3. `panel` is drawn by the closure `above` of `focus.page.page_under`, and `over` last in the root. `panel` is told where
   `over` is, so that a press on what is offered does not close the field.
4. `update(page, msg, m)` for what they send. `add(page, m)` is the command "Add property".

| Wish | What the window does |
|---|---|
| `Attend(spot)` | the keyboard, at `Spot.id(panel)`, with `panel` from `focus.page.above_in(page).child(...)` down to the key given to it; `Page` is the page itself |
| `Ask` | `answer(snapshot, m)` |
| `Need(need)` | what it does for the text of a page, in the list that `with_links` gives |
| `Link { to, words }` | `put_link(page, link, m)`, with a wiki link: no other works in a property |
| `Hold { name, kind }` | keeps `kind` in the settings of the vault, or takes the name out of them |
| `Follow { target, beside }` | goes where the link leads, as from the text |
| `Say(words)` | shows them |

## What the note gets

- Only the lines of the property that changes are written. What is written in a way that is not understood stays as text:
  the whole of it when the YAML is wrong, or the one property that holds a map or a text of several lines.
- A value is in the note as soon as it is one, so nothing waits for the field to close. What is written from the time a
  field opens until it closes is undone at once, and Escape puts back what was there.
- When the type of a property changes, its value follows only if nothing of it is lost.

## Keys

| Key | On a row | In a field |
|---|---|---|
| Up, Down | the row above or below; the text after the last one | in what is offered, the day before or after, or another row |
| Left, Right | the sign, the name, the value | another item of the list, from the start of this one |
| Enter | writes the value or the name, turns a box, opens the menu | keeps it and goes on; in a list, to the next item |
| Escape | the text | puts back what was there |
| Alt Up, Alt Down | moves the property | |
| Delete | empties the value; on the name, removes the property | |
| Ctrl Enter | follows the link | |
| Shift F10 | the menu | |

Tab goes from a value to the next one. A comma ends an item, and quotes keep a comma in one.

## Differences from the first version

- Each property has a row and a field, in place of the lines of its YAML with the caret in them.
- The names, the values, the tags and the links of the other notes are offered.
- A date has a month to choose from, and Up and Down go from day to day.
- A property is renamed, moved with its sign or with the keyboard, and removed.
- The type that is chosen converts the value when nothing of it is lost.
- What is wrong with a value is told once Enter is pressed, and no longer at each key that is refused.
