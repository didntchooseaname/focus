# The slash menu

Type `/` at the start of a line or after a space: a list opens under the caret. The `+` beside a block, or Ctrl Shift Enter, opens it on a new line below. Back to [[index|Help]].

## Using it

Keep typing to filter. The words of your language and of English both work: `/table` finds the table everywhere. Enter inserts, Escape closes, and erasing the `/` gives up. What you used last comes first.

## What it inserts

| Group | Entries |
|---|---|
| Formatting | headings, bold, italic, strikethrough, highlight, code, quote, rule |
| Lists | bullets, numbers, tasks |
| Blocks | code, table, callouts, foldable block, formula, footnote, comment |
| Links and media | note, address, embedded note, picture, tag, file |
| Diagrams | flowchart, sequence, states, classes, entities, Gantt, pie, mind map, timeline |
| Insertions | date, time, template, property, table of contents |
| AI | the actions of the assistant |
| Ops | journal entry, finding, host, credential, variable, command, evidence |

An entry that cannot be used yet is shown, and says why.

## Diagrams

A code block whose language is `mermaid` shows as a drawing. Press it to change its code: the drawing follows under it.

```mermaid
flowchart LR
  A[Start] --> B{Question}
  B -->|yes| C[Do it]
  B -->|no| D[Stop]
```

A box can lead to a note: see [[links-and-embeds|Links and embeds]].
