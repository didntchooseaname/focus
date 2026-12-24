# `focus.view.calendar`

A month, with the days that have a note. It follows the rule of `focus/view/README.md`.

## Using it

1. `Panel.new(days, first, today)`, with `focus.daily.Days.new(folder, pattern)` of the settings, and the day that weeks begin with: the one of the settings, or `first_day(language)`.
2. `arrange(days, first)` when the settings or the language change, `be_on(today)` when a day begins. What is as it was costs nothing.
3. `look(snapshot)` whenever `is_stale()` says so: at the start, after `vault_changed()` and when another month shows.
4. `panel` draws it. `Spot.id` tells where the keyboard goes.

| Wish | What the window does |
|---|---|
| `Open(opening)` | shows the note of the day |
| `Make { date, path, place }` | makes the note at `path` with the template of the settings, filled for that day, without taking the place of a file that is there, then shows it |
| `Attend(spot)` | the keyboard, at `Spot.id` |

The command "Open today's note" is the same as `Make` for today, or `Open` when `Snapshot.note_at(days.path(today))` has one.

## A month in a field

`picker` draws a small month for what writes a date, as the properties of a note. It keeps nothing: `Picking` has the day
that shows, and `Picking.after` tells where a key goes.

## Keys

The arrows go to the days around, in the direction of the language. Page up and page down go to the same day of another month, with Shift of another year. Home and End go to the ends of the week, Ctrl+Home to today. Enter opens the note of the day or makes it, Ctrl+Enter in a new tab. The days are one stop of Tab.

## Files

- `month.blood`: the weeks that show and the ways between days.
- `panel.blood`: the state, the messages, the keyboard.
- `view.blood`: the drawing.

## What differs from the Rust version

- A click on a day without a note makes no file. It goes to the day, and the button under the month, Enter or a second click makes the note.
- The month always has six weeks, so that what is under it stays in its place.
- The name of the month is between the ways to the month before and to the next one.
- Ctrl+Home goes to today, and the button for it says so.
- The middle button opens the note of a day in a new tab, as Ctrl and a click do.
- At midnight the calendar goes to the new day with a reader who was on the day before.
- The calendar stays in the years 1 to 9999, which are those that names of notes can have.
