# Links and embeds

A link counts wherever it is written, and it stays right when a note is renamed or moved. Back to [[index|Help]].

## Writing them

| You write | Meaning |
|---|---|
| `[[Note]]` | link to a note, by its name |
| `[[Note\|words]]` | the same, shown as `words` |
| `[[Note#Heading]]` | link to a heading |
| `[[Note#^block]]` | link to the block that ends with `^block` |
| `[words](folder/note.md)` | Markdown link, from the folder of the note |
| `![[Note]]` | the note, embedded in place |
| `![[picture.png\|300]]` | picture, 300 points wide |
| `#tag/part` | tag |
| `[^1]` | footnote, written `[^1]: words` on a line of its own |

Click a link to follow it, Ctrl click to open it in a new tab. The link of a note that is not there offers to make it.

## Where a name leads

Focus reads names as Obsidian does: a path from the note, a path from the root of the vault, the file that has this name, then an alias given in the properties of a note.

## Everywhere in a note

Links count in the text, in tables and callouts, in the properties, in a canvas, and in the boxes of a diagram (`A["See [[Note]]"]`). All of them follow a rename. Settings, section Files and links, can turn this off.

## Around a note

The Links page on the right has the notes that lead here, those that name this note without a link, where its own links go, and those that lead nowhere, with what they may have meant. A mention becomes a link in one press, and all of them at once. Everything can be undone.

> [!note] Callouts
> A quote that starts with `[!note]`, `[!warning]` or another kind of Obsidian shows as this box. `[!note]-` starts closed and `[!note]+` open.
