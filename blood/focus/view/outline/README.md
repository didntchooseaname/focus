# `focus.view.outline`

The headings of the note that shows, to go through it. It follows the rule of `focus/view/README.md`, and it knows no note: an `Entry` has a level, a name and a place, which can be a page as well.

## Using it

1. `Panel.resize(height, density)` whenever the panel changes size.
2. `Panel.show(of, entries)` when what shows is another text, or when its headings changed. `of` names it: what is folded stays so as long as it is the same.
3. `Panel.look_at(place)` as the reader moves: the heading above that place is marked.
4. `panel` draws it, and `over` draws its menu, last in the root of the window.

| Wish | What the window does |
|---|---|
| `Show(place)` | shows this place, the keyboard stays in the panel |
| `Go(place)` | shows this place and gives it the keyboard |
| `CopyLink(name)` | the clipboard, with a link to this heading of the note |
| `Attend(spot)` | the keyboard, at `Spot.id` |

## Files

- `panel.blood`: the state, what is folded, the messages, the wishes.
- `deeds.blood`: the menu and the keyboard.
- `view.blood`: the drawing.

## What differs from the Rust version

- The heading that the reader is under is marked, and follows the scroll and the caret.
- The arrows, the letters of a name, Home and End go through it, and it is one stop of Tab.
- Left and Right fold a heading. All of them can be folded or opened from the menu.
- A heading is as deep as those that it is under: a jump from the first level to the third leaves no hole.
- A link to a heading can be copied.
