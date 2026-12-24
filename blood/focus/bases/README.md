# focus.bases

Tables of notes, as `.base` files describe them: filters, formulas, groups and summaries, in the
language that Obsidian documents.

```blood
let base = Base.load(root, "Work.base")?
let at = base.view_named(.Some("To do"))?                       // the first view for `.None`
let request = Request { view_at: at, shown_in: .Some(path), now: Moment.from_time(std.sys.Clock.wall()) }
let table = base.table(snapshot, request, stop)?                // nothing once `stop` is cancelled
for row in table.rows { for cell in row.cells { .. } }          // each a `Value`, or why there is none
base.change(at, .Sort([key]))                                   // what the reader does with a view
let text = with_change(text, at, .Sort([key]))?                 // the same, in the text of the file
```

- `base.blood`: `Base`, what a file says, and its shape. `document.blood` reads the YAML.
- `table.blood`: `Request`, `Table`, `Row`, `Group`. `plan.blood`: the columns and the formulas of a
  view, read once for all of its rows.
- `value/`: `Value`, the one type of what a property, a formula or a cell holds, and how two compare.
- `moment.blood` and `moment/`: dates, durations and their texts.
- `formula/`: the language. `lexer`, `parser` and `names` make a `Program`, `evaluate` runs it, and
  `functions` lists all that can be called.
- `cover.blood`: what the card of a row shows: a file of the vault, an address or a color.
- `change.blood`: what a reader changes in a view, in the base and in its text.
- `first.blood`: `first_text`, the text of a new base for the notes of a folder, with the five properties that the most of
  them have. One that fewer than a note in ten has is left out, and so is what no reader looks for, as `cssclasses`.
- `summaries.blood`: the 14 summaries that are built in.
- `vault_reads.blood` and `births.blood`: what the formulas read of the vault and of the disk.
- `problem.blood`: the failures and their messages.

A view of any kind gives its rows: `Table.kind` says how the base wants them shown, and the interface
decides what it can draw.

## How a table is made

A program is an arena of expressions: names are looked up once, when it is read, and so are the
regular expressions, the number of arguments and the formulas that need one another. A row then runs
it without a map of names. The rows are filtered on every core, sorted, cut at the limit, and only
those that are left have their cells made. A formula that several columns need runs once for a row.

`Request.words` leaves the rows that have the words of a reader in their name or in a cell. A column that is a
property says what it holds, and a row what its note has written there, for an interface that edits it.

## What is written in a base

`with_change` changes the lines of what was asked, and keeps every other byte: comments, order, quotes and ends of
lines. The text is then read again and compared with the change made in the base. When they are not the same, or when
the text has no such lines, as with `views: [{..}]` on one line, it is `Unwritable` and nothing is given.

## What keeps a base from hurting

A base file can come from anyone. Every bound is an error that has its own message, and none is a trap:

- 1 MiB of YAML, 48 levels, and 200,000 values once each alias stands for what it names;
- a formula nests 100 deep, with 64 formulas that need one another in a line, and 256 deep as it runs;
- a cell is worth 4 million steps. A value that is made or copied is one, and so are 64 bytes of text.
  A text ends at 1 MiB;
- a regular expression runs in a time that follows the length of the text;
- a base is read inside the vault alone, links resolved.

## What differs from the Rust version

Both gave the same for 19,915 of 20,000 formulas made at random. The others are explained below, or
come from what the two tests do not share: the zone of the clock and the size of a note.

Better here:

- A cell can be an icon, an image or HTML. There, one such cell refused the whole table.
- `reduce([acc, acc], 0)`, a chain of `replace` and a `join` of long texts end in an error. There,
  they fill the memory.
- `random()` gives the same numbers when the same table is made again, so its rows do not jump.
- A failure of a filter names the first row that fails, in the order of the files, and not one that
  changes from run to run.
- A direction that is neither `ASC` nor `DESC`, like any value of the wrong shape, says where it is
  in the file.
- A filter can be `true` or a number, and the name of a view can be a number.

- A view can be changed and written, a table has the words that a reader looks for, and it knows the types of its columns.

Different, and of no matter:

- Texts are sorted in the order of the file tree: `file9` is before `file10`.
- `this` in a table that nothing shows is refused with a message, and is not an empty value.
- The words of the errors are others.
- `min` and `max` of values that hold an empty one are empty, even when another is a text.
- `link("#Part")` leads to the note that the formula is about, as `[[#Part]]` does in it.
- `toFixed` counts at most 100 decimals, and those after the 18th are zeros.
- `file.ctime` is known on Linux alone, because `std` tells the birth of a file nowhere else.
