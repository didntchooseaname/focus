# focus.operating

What the panels of the engagements ask for and must not wait for: reading the notes of an engagement,
changing them, and finding the commands of the vault. It draws nothing.

    let o = focus.operating.Operator.new()?          // the window waits for o.descriptor()
    fork { o.serve() }                               // until o.close()
    o.open(ground, last)                             // the folder of the engagements, and the last one
    o.read_commands(vault.reader(), folders)         // then o.catch_up() when notes change
    let number = o.do(.Clock(.Start))                // its answer has this number
    for news in o.news() { .. }

- `board.blood`: what a window shows. `Ground` says where the engagements are, `Listing` which there are,
  and `Board` is the one that is open: its notes, each read once, its figures, its variables.
- `deed.blood`: what can be asked, `Deed`, what comes of it, `Answer`, and why it was not done, `Failure`.
- `operator.blood`: `Operator` and its `News`.
- `work.blood`: the task of the engagement. `library.blood`: the task of the commands.

## Rules

- A deed reads the note again before it changes it, and keeps a version of it. What was typed elsewhere
  since stays.
- After a deed the notes are read again. The board comes before the answer, and only when it is another.
- `look` tells that notes changed. Several in a row are read once.
- `Board`, `Answer` and `Deed` may hold secrets: none of them can be printed.
- A command is found by what is written and by what the screen shows in its place, where the secrets are
  hidden. Of the questions that wait, only the last one is answered.
- A file that the reader chooses is read up to 64 MiB, and refused whole over it.

## What differs from the Rust version

- An engagement whose README cannot be read is told, with the reason. It was left out of the list.
- What is asked is done one after the other, in the order it was asked. Two writes to one note could run
  at the same time.
- The commands follow the notes: they were read when the program started or when the settings changed,
  and a command written since was not found.
- A command is found by its filled form with the secrets hidden, so that no search tells one.
