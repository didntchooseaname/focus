# `focus.view`

What every panel of the window says the same way, and the rule they all follow. `focus.view.search` is the model, and `focus.view.files` shows menus, dialogs and changes in the vault: read them before writing another.

A panel is a package `focus.view.<name>` in `focus/view/<name>/`. It knows neither the window nor the other panels, and it can be tested without either.

## What it has

- **State**: `pub struct Panel`, plain values that can be thrown away. It holds no reader, no channel and no thread. `Panel.new()` makes an empty one.
- **Messages**: `pub enum Msg`, what the reader does in it. `Panel.update(mut p, move msg, density) -> Vec<Wish>` changes the state and returns at once: it never reads a file, runs a program or waits.
- **Wishes**: `pub enum Wish`, what the panel cannot do itself: show a note (`focus.view.Opening`), look for something, write in the vault. The window grants them.
- **What gets the keyboard**: `pub enum Spot` with `Spot.id(panel)`, wished with `Attend(Spot)`.
- **Drawing**: `pub fn panel(mut v: ui.View<Msg>, t, m, key, p: Panel, density)`, with its own `Msg`. The window nests it with `v.scope("search", { move one => .Search(one) }) { mut v => .. }`, so nothing here takes a function that wraps messages. A menu or a dialog is drawn by a second function, `over`, that the window nests last in its root.

What the world answers comes by a function of its own (`Panel.answer`), with what is needed to read it as parameters (`s: focus.core.Snapshot`), never kept.

## What takes time

It belongs to a package without a window (`focus.find` for the search), which has tasks of its own and talks through a `focus.wire.Wire`: orders one way, news the other, a descriptor that wakes the window. `focus.app.Hands` has them all at work.

- A question has a number. The panel waits for the last one, and an answer with another number is dropped.
- A new question stops the one before (`std.tasks.CancelSource`), so that typing never queues work.
- When the vault changes, the panel asks again and the reader stays where they are.

## Drawing

- Only what shows is drawn: a list that can grow is a `ui.VList`. Its heights are made when the content changes, not on each frame.
- What is drawn is made ready in `update`: no sorting, no formatting of long lists, no search in `panel`.
- Everything comes from `focus.kit` (colors, sizes, controls). What two panels need goes into the kit.
- Each text is a message of `locales/`, in every language. Each control has a name for a screen reader. What the toolkit cannot guess is said where it is drawn: `v.stands_as` for a tab, a row of a tree with its level, a menu, a card or a message, `focus.kit.fold_flag` for what folds, and `ui.CURRENT` for the row that the arrows are on while a field keeps the keyboard.
- Everything can be done with the keyboard: arrows, Enter, Escape. A field that answers keys itself is a `focus.kit.keyed_field`.

## In a language read from the right

The window turns the boxes (`ui.Box.dir`) and `focus.kit` turns its icons, its menus and its tooltips. A panel is written as if it was read from the left, with a few things to mind:

- **Keys**: the rows of `focus.view.list` hear Right for what goes in, whatever arrow was pressed. A panel that takes its events itself passes them through `focus.kit.along`, and binds what `focus.kit.keys_along` gives.
- **What floats at a point**: `focus.kit.side_along` for its side, `focus.kit.box_at` for the box around it.
- **A line drawn in several pieces** is read its own way, or its pieces change places: `focus.kit.marked_text`, or `focus.kit.pieces` with a style for each. A line of code or of a note in one piece stands at its own side: `focus.kit.own_side`.
- **What is worked out from `event.x`** goes from the left of the box: ask `v.dir()`.

## Tests

`update` and what it wishes are tested as plain functions. The drawing is tested with `ui.Scene`, without a window. What crosses threads is tested in the package that has the threads.
