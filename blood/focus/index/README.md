# focus.index

Keeps what `focus.search` needs to answer: the postings of the text, the catalog of the notes and
the palette of their names, for one vault.

```blood
let index = focus.index.Index.open(vault.reader(), .Some(focus.index.Place { root, file }))
index.catch_up()                               // on a task that may take its time
index.named("kerb", recent, 20)                // the names, at once
index.files_named("scan", 20)                  // the files that are no notes, by their names
index.search(query.root, options, cancel)      // the text; needs focus.search.Notes
index.mentions(note, options, cancel)           // what names a note without a link to it
index.replacements(query.root, with, options, cancel)   // what other words in place of these would change
index.save()?
index.release()
```

- `share` gives the same index to another thread. One thread catches up while the others ask: they
  get what was known before, and wait at most while one lot of 256 notes is added.
- `catch_up` does nothing when the vault has not changed. The names are ready first. Those
  of the files are made again only when a file came, went or changed.
- Nobody has to tell it what changed: it compares the path, the size and the time of each note with
  what it indexed. An id that names another note than last time is read again.
- `save` writes the file whole, so it does so only when 256 notes were read, changed or went since. Fewer are
  read again at the next start, which is soon done. A day of writing in a few notes writes it once.
- The file of the index is a cache. When it is damaged, or made for another folder, the notes are
  read again.
