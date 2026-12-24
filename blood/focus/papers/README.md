# focus.papers

Reads the PDF documents of a vault while the window goes on: `focus.pdf` paints and reads, and this package has it do so
on a task, in the order that a reader needs.

```blood
let l = Library.new()?
l.use_fonts(folder)
scope {
    let work = fork { l.serve() }
    l.want(seat, Want { paper, tiles, words, query })   // all that this view needs now
    for one in move l.news() { .. }                     // when `l.descriptor()` is ready
    l.leave(seat)
    l.close()
    work.join_ok()
}
l.release()
```

- A view says all that it needs each time, with what it has already: a part of a page, or the words of one, comes once as
  long as it stays among those that are needed. Who scrolls fast is not made to wait for the pages that went by.
- What shows is painted first, then the words are read, then the document is searched, one page at a time, from
  `Want.first` on. `Found` comes for each page that has a hit, and once more with `is_all`.
- The fonts of the app are read out of `folder` for the first document, on the task.
- Another `edition` reads the file again. A document is let go once no view shows it.
- `library.blood`: what the window calls. `desk.blood`: what is still to do. `work.blood`: the task, and how a file of the
  vault is opened: never one outside of it, whatever a link says.
