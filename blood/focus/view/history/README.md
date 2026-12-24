# `focus.view.history`

What a note was, and going back to it. The panel shows the versions of a note and the conflict copies beside it, compares one with the note, and gives the note back all of it or only some of its changes. It follows the rule of `focus/view/README.md`; what reads the disk is in `focus.versions`.

## Using it

1. Save the note, then `Panel.open(note, title, copy)`. `copy` is the path of the conflict copy to begin with, or empty.
2. `Panel.resize` when the window or the text of the notes changes, `Panel.settle` before a frame, and `over` last in the root.
3. Grant each `Wish`:

| Wish | What the window does | What it calls then |
|---|---|---|
| `List(note)` | `Versions.list` | `wait_for_list`, and `listed` when the answer comes |
| `Compare { note, source }` | `Versions.compare` | `wait_for_comparison`, and `compared` when the answer comes |
| `Save(writing)` | `Order.Save` | `saved` with the outcome |
| `Act(act)` | `Order.Act`; it is always `Trash` | `acted` with the outcome |
| `Copy(text)` | the clipboard | |
| `Say(notice)` | a message at the foot of the window; its `undo` goes to `Order.Save` | |
| `Attend(spot)` | the keyboard, at `Spot.id` | |
| `Close` | the keyboard goes back to the note | |

4. `Panel.refresh` when the vault changed.

Nothing is written but by `Save` and `Act`. A save says which text it was compared with, so a note that another program changed meanwhile is not written over: the panel compares again and says so.

## Files

- `panel.blood`: the state, the messages, the wishes.
- `answers.blood`: what comes back from `focus.versions`.
- `moving.blood`: the sizes, the keyboard, the wheel.
- `lines.blood`: a comparison cut in rows.
- `labels.blood`: the words.
- `view.blood`: the drawing.

## What differs from the Rust version

- One view does what a list of changes and a second window for merging did: each change of a version, or of a conflict copy, can be taken alone. Without a choice, "Restore" takes all of it.
- What was restored can be undone from the message that says so. The undo leaves a version too.
- After a version is restored the panel closes on the note. After a conflict copy it stays, and offers to move the copy to the trash.
- A line that is too long goes on under itself, where its end was cut off.
- Each word that changed in a line is marked, up to half of the line.
- The lines that did not change can be opened where they are folded.
- The versions are grouped by day, with "Today" and "Yesterday".
- The changes that were chosen are kept when the note changes on the disk, as far as they are still there.
- The conflict copies show when the history is off, or when its folder cannot be used.
- A link in the rendered text of a version leads nowhere.
- The side of a change is not chosen with Left and Right any more: they go between the list and the changes, and Space takes a change.
- A note without a version has the sentence alone, with the keyboard on the button that closes. There was an empty list beside it, and an empty foot.
