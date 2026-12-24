# `focus.tabling`

Makes the tables of `focus.bases` on a task beside the window, for any number of tables at once: the tab of a `.base` file, the blocks of a note.

```blood
let tabling = focus.tabling.Tabling.new()?
fork { tabling.serve() }                       // until `close`
tabling.open(index.share(), root)              // again when the index is another one
let number = tabling.ask(Question { seat, of: .File("Work.base") })
for news in tabling.news() { .. }              // once `descriptor()` can be read
tabling.leave(seat)                            // its table is not shown any more
```

- **A seat** is a table that shows. It gets the answer to its last question only: a new one stops the one before, also in the middle of a table.
- **`has`** is the text and the base that the table has. While the text is still the same, its base is used, with what the reader changed in it and did not write. When somebody else wrote the file, what it says now counts.
- **`Named(link)`** is a file as the note `shown_in` calls it: it is looked for here, as a link of the vault, and `Answer.path` says which one it is.
- **An answer** has the base when it could be read, even without a table: the names of the other views can still show, beside the reason.
