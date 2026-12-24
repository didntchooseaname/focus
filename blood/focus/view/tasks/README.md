# `focus.view.tasks`

The tasks of the vault, note by note. It follows the rule of `focus/view/README.md`.

## Using it

1. `Panel.leave_out(folder)` with the folder of the templates, whose tasks are nobody's.
2. `Panel.resize(size, density)`. In a panel as wide as the foot of the window, the field and the choice are on one line.
3. `list_tasks(snapshot)` whenever `is_stale()` says so: at the start, after `vault_changed()` and after an answer. Only the notes whose text changed are read again.
4. `panel` draws it. `Spot.id` tells where the keyboard goes.

| Wish | What the window does |
|---|---|
| `Open(opening)` | shows the note at the line of the task |
| `Act(act)` | gives it to the desk, then the answer to `Panel.acted(act, outcome, m)`; the only act is `ToggleTask` |
| `Copy(text)` | the clipboard |
| `Say(words)` | a message at the foot of the window: the task was not changed |
| `Attend(spot)` | the keyboard, at `Spot.id` |

## Files

- `groups.blood`: the tasks of each note, their words without the marks of Markdown, the lines that they take.
- `panel.blood`: the state, the messages, the keyboard.
- `view.blood`: the drawing.

## What differs from the Rust version

- A task that is checked stays where it is until the reader chooses again what shows. The same key, or the same click, takes a slip back. It left the list at once, and there was no way back from the panel.
- Words find tasks, in what they say and in the title of their note, without accents or capitals.
- A long task takes up to three lines. It was cut at the end of the first.
- Space checks a task. Enter opens it, Ctrl with Enter or a click does so in a new tab, Ctrl+C copies it.
- Notes fold, with Left, Right and Space or their arrow.
- An empty list says why: no task in the vault, none left to do, none done yet, none with these words.
- The number of the line is not shown.
- Links, code and strong words read as plain text: the toolkit has no text with several styles on one line that is right in Arabic too.
- The rows are one stop of Tab.
