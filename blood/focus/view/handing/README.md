# `focus.view.handing`

What the reader is told of the files and pictures that it gave to the vault: pasted in a note (`Attach`), dropped on
a folder of the tree (`BringIn`), and taken back (`TakeBack`).

The window calls `told(m, act, outcome)` when one of these acts is done and shows the `Notice` that it gives, if any.
The undo of the notice is an act. `copying_words` says how far `News.Copying` is; `Desk.halt` stops it.

## What differs from the Rust version

- What was pasted or dropped can be taken back from the message: it goes to the trash of the vault, unless it was
  changed since.
- A file of the vault that is dropped on a note is named where it is, and not copied beside the note.
- A file dropped on the folder where it is stays the only one, and says so.
- A hidden file is refused, since the tree would not show it, where the Rust version copies it out of sight.
- What is stopped or cut leaves no half of a file and no half of a folder.
- What was left out is told with its reason. An attachment may have 1 GiB, where the Rust version refuses
  more than 100 MiB, and none of it is in memory.
- A link that is given is not followed, for its target was not given; the message says so.
