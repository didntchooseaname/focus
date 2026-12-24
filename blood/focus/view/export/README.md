# `focus.view.export`

The card that takes a note, a folder or the vault out as pages, Markdown, PDF or an archive. The work is in `focus.transfer`.

- `Panel.open(origin, reach, defaults)` opens it. `Origin` is what the reader is on; what cannot leave from there has no button. `Defaults` are the choices of the settings, the folder where an export goes and the folder of the reader.
- `Panel.update(msg, m)` answers with what it wishes. `Export` is granted by saving the notes, then `Porter.export`, whose number goes to `Panel.started`. `Stop` is `Porter.halt`. `ChooseFolder` asks the system, and the answer goes to `Panel.choose`.
- `Panel.hear(news, m)` takes every news of the porter, and lets go of those of other errands.
- `Panel.resize(window)` gives the size of the window, `over` draws the card, `Spot.id` tells where the keyboard goes.

An export goes on when the card is closed: it is told in a message at the end, and the card shows it when it opens again. The button that exports keeps its place and does nothing meanwhile, so that a double click does not stop what it started.

## What differs from the Rust version

- What the reader chose, and the folder, are kept until the settings say something else. The Rust one started from the settings each time.
- A folder and the vault can be PDF files too, one for each note.
- What is missing is told under each note, with the reason, and is copied with the report.
- The folder can be written with `~`. One that is in the vault is told: what is exported there becomes part of it.
- The card can be closed while an export works. It stopped the export before.
