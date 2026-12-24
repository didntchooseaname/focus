# Getting started

A vault, a window, and one page where you read and write. Back to [[index|Help]].

## Open a vault

A vault is a folder of Markdown files. Ctrl Shift O goes to another one, and the latest are listed there. The next start opens the last vault with its tabs, each where you left it.

Focus writes in the vault only what you ask for. Its caches are in `~/.cache/focus`, the versions of your notes and the conversations in `~/.local/share/focus`, your settings in `~/.config/focus`.

A vault from someone else may have links that lead out of it, or plugins. Focus then asks whether you trust it. Until you do, the assistant and the agents can read it and change nothing.

## The window

- On the left: files, search, tags, bookmarks and the calendar of the daily notes. Ctrl Shift B shows or hides them.
- On the right: the outline of the note, its links, what is known of it, the graph around it and the assistant. Ctrl Alt B.
- At the bottom: the tasks of the vault and the links that lead nowhere. Ctrl J.
- In the middle, tabs. Drag one to an end of the page, or press Ctrl \, to have two notes side by side.

F6 goes from one part to the next without the pointer.

## The palette

Ctrl K finds a note, a picture or any file by a part of its name. Enter opens it, Ctrl Enter opens it in a new tab. The last line makes the note when there is none of that name.

| You type first | Finds |
|---|---|
| nothing | notes and files |
| `>` | commands |
| `#` | tags |
| `@` | headings of the note |
| `/` | lines of every note |

## Writing and reading

In Live, the note looks as it reads and you write in it. The marks of Markdown show around the caret only. Edit shows the note as it is in the file, marks and all. In Read nothing can be changed by mistake. Ctrl E goes from writing to reading and back. Alt Enter opens the link at the caret.

- Point at a block: the handle beside it carries it elsewhere, and `+` adds one below. Several blocks that are selected move together.
- Tables are written cell by cell, formulas and diagrams show under their code while you type.
- A pasted picture goes to the folder of the attachments, with a link where the caret is.

Focus saves a moment after your last letter. When another program changed the note, both changes are kept if they are on different lines. Otherwise a bar asks which text stays, or keeps both.

> [!note] Going back
> Ctrl Z undoes, also after a save. The versions of a note go further back: right click on its tab, then Versions. You can take back all of a version, or only some of its changes.
