# focus.transfer

Takes notes out of a vault and brings files into it, on a task of its own. It has no window: `focus.view.export`, `focus.view.import` and `focus.view.attachments` show what it does.

## Use

`Porter` is for a window. `Porter.serve` runs on its task until `close`; `Porter.open` gives it a vault and three folders (`Places`). Each errand has a number, and `Porter.news` tells what happened to it: how far it is (`Reached`), then its end.

- `export` takes a `Shipment`: one note, a folder or the vault (`Extent`), as pages, standard Markdown, PDF or an archive (`Format`), into a folder of the disk. The answer is `Shipped`: what was made, where, what printed it, and what is `Missing`.
- `look` reads a file or a folder and answers a `Preview`; nothing is written. `aim` does it again for another folder of the vault. `bring` brings what was looked at, as it was then; `forget` lets go of it.
- `plan_tidy` finds how the attachments would be tidied.
- `copy_note` makes a note as it is pasted in another program, as a piece of a page or as standard Markdown.
- `halt` stops an errand and those before it.

`export_notes`, `preview_of` and `land` do the same without a task, for a program without a window.

`Porter.serve` is given what has the vault take in the files, which is `Desk.take_in`. Until then they are in its folder and it does not know them.

## An export

- One note is a file with its name, and a folder `Name files` when it brings others. A folder or the vault is a new folder with the same order inside; what comes from elsewhere in the vault is in `files`. The pages share the fonts, in `files/fonts.css`.
- Nothing is written over: a name that is taken gets a number. After a stop or a failure, nothing that it made is left.
- Links lead to the note or to the file where the export has it. A link to a note that does not leave is words.
- What the vault leaves out, or is out of it behind a link, does not leave. It is told.
- An archive has all the files, where the vault has them, in a folder with its name. It is written a file at a time, and can be larger than the memory.

## An import

- The files wait in `imports` in the cache, in a folder that only the reader opens and whose name cannot be guessed. It goes after the import, a stop or a failure. What a power cut leaves goes at the next import; the folder of another window that is at work stays.
- They come into the vault at once, by `Reader.start_import`. The folders that the vault does not have come with them, so a stop leaves none.

## What differs from the Rust version

- Several notes can be PDF files too, one for each.
- The files that a note links to go with it, and the links lead to them. The Rust one brought the pictures only, beside each page, and a picture that was in another folder was lost.
- A picture is asked for where the note is that shows it, and is copied once for all the pages.
- What is missing in an export is told for each note: a picture that is not there, a note that it shows, letters that no font has.
- A stop or a failure takes away what was made until then.
- Pages that go out together have their fonts once, and not in each of them.
- An archive has all the files of the folder or of the vault, and not only those that a note names: the canvases and the rest too. It does not have to fit in the memory, and has the dates of the files.
- An archive that comes from here comes back as the folder that it was, and not in another one.
- An import can make the folder where it goes. What the preview showed is what comes, even when the file changed since.
- Two windows that import do not disturb each other.
