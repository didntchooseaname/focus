# `focus.linking`

Reads what the panels of the links show, on two tasks beside the window: one for what is around a note and for the broken links, one for the mentions, which have to look at many texts.

```blood
let linking = focus.linking.Linking.new()?
fork { linking.serve() }                       // until `close`
linking.open(index.share())                    // again when the index is another one
panel.wait_for(linking.around(note))           // the number of the answer
for news in linking.news() { .. }              // once `descriptor()` can be read
```

- `around(note)`: the notes that link to it with the lines of the links, where its own links lead, and what the broken ones ask for.
- `mentions(note)`: the notes that name it without a link, with the words for `focus.desk.Act.LinkWords`. It looks for half a second at most, and says when there may be more. A new question stops the one before.
- `broken(without)`: every broken link of the vault by what it asks for, the most wanted first, but for those of one folder.
- `renaming(from, to)`: what giving a tag another name would change, by reading each note that has it. Nothing is written.

## Files

- `linking.blood`: the tasks, the questions and the news.
- `around.blood`, `mentions.blood`: the answers.
- `near.blood`: the names that a broken link may have meant. Case, accents, spaces and signs do not count, and a few letters may be other ones, but a digit may not: `10.10.11.5` is not what `10.10.11.6` meant.
- `excerpt.blood`: a line as it reads, without the marks of Markdown, with the place of the link in it.
