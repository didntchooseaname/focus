# `focus.view.card`

A card over the window for a work on many files: the export, the import and the attachments. The panel has the state and the words, this has the frame.

- `card(v, t, key, look, close, body, foot)` draws the veil, the head with its button, the body, which scrolls when the window is low, and a line of buttons. Escape and a click beside it send `close`. `foot_place` and `body_place` tell where the panel draws, for the keyboard.
- `part` is a control under its name, `counts` are numbers over what they count, `progress` is a line and a bar.
- `Ledger` is the list of what is told of many files, under titles. A line is a sentence, a file with its reason, or a file with what it becomes under it. Only the lines that show are drawn. The arrows go through it, and `Ledger.text` is what is copied. The panel gives it its height with `resize`.

The body of a `part` that has closures of its own, such as a field, is a function: the compiler does not take a closure in a closure that is given to a function of another package.
