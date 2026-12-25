# focus.core

A vault: a folder of Markdown notes, what they say and link to, and every change made to it.

```blood
let v = Vault.open(root, VaultOptions { cache: .Some(folder) })?
defer v.release()
v.keep_history(.Some(history))
v.restore()                          // what the cache knows, at once
let report = v.scan()                // then what is on the disk
let r = v.reader()                   // one for each task that reads
defer r.release()
let notes = r.read { s => s.linked_from(id) }
```

- One owner changes a `Vault`. Any number of `Reader` read it from other tasks, also during a scan:
  each sees a whole `Snapshot`, which does not change under it. `Vault.changes` tells what is new.
- `start_scan`, `start_look`, `start_import` and `start_delivery` give work that holds nothing of the vault.
  Run it in another task and give it back with `finish_scan`, `finish_import` or `finish_delivery`.
- `start_delivery` is for what a reader gives by hand: a picture of the clipboard for a note, files dropped on a
  folder. It tells what became of each, in their order, and `take_back` puts what is new in the trash.
- `follow` gives other options to a vault that is open. It tells whether a scan has to come after. The
  notes keep their ids, those that are left out and come back too, and a scan that began before brings
  nothing in.
- What takes long asks `go_on` between two steps, and stops when the answer is no.

## Files

- `types.blood`, `parse.blood`, `blocks.blood`, `links.blood`, `yaml.blood`, `chars.blood`,
  `canvas.blood`: `parse(source) -> ParsedMeta`.
- `named.blood`: the files that a note names without a link: a `src` or a `href` of its HTML, a picture
  in a property, what the cards and the groups of a canvas show. They are in `ParsedMeta.named` and are
  no links: no graph, no backlink, no broken link has them.
- `paths.blood`: paths from the root. `props.blood`: what a property holds. `obsidian.blood`: what the
  settings of Obsidian say. `attachments.blood`: the rules for attachments.
- `snapshot/`: the tables behind a `Snapshot`, how a link finds its file, and the questions.
- `edit/`: new texts from old ones, without the disk: links, tags, joins, extracts, other words. `part.blood` says
  which part of a note goes to a new one and what that one is called, `definitions.blood` which footnotes and named
  addresses go along, stay, or are in both. `noted_properties` says where each property is written, and
  `property_edits`, `renaming_edits` and `moving_edits` change one of them.
- `scan/`: how a vault learns what is on the disk: the scan, its rules, the watcher and the cache.
- `arrivals/`: what comes from outside the vault: an import, a picture that is pasted, files that are dropped, and
  the names that they get.
- `Snapshot.property_names` and `Snapshot.values_of` say what the notes have for their properties, to offer it.
- `vault/`: what reads and writes the notes. `save.blood` is the only place where a note is written over.
  A change of many notes gives an `Undo`, which gives every note its text back unless it changed since,
  and whose own `Undo` does the change again.
- `Vault.replace_words` writes the edits of many notes that `focus.search.replacements` planned with
  `reworded`: words change in a text, and in a property or a canvas where they are text too.
- `Vault.set_property` gives one property of a note another value, adds it or takes it away, and changes its lines
  alone: comments, quotes, order and ends of lines stay. It refuses when the note has another value than `seen`, and a
  map or a text of several lines. `Vault.write_base` writes a `.base` file that is still what was read.
  `Vault.create_base` makes one where nothing is, and `Vault.take_back` puts it in the trash unless it was changed.

A part of a note goes to a note of its own in two steps, so that a reader can say another name:

```blood
let asked = r.read { s => s.to_extract(note, seen, selected, habits) } ?? return   // no section here
let report = v.extract(note, asked.what, { _ => true })?                            // asked.links will follow
v.undo(report.files.undo, { _ => true })?                                           // the new note goes too
```

## What is promised

- A note is written back byte for byte outside of the edit that was asked for.
- A note that another program changed is never written over in silence. Its text stays in the note,
  goes to the history, or to a copy beside it. A text that a cut save left is found at the next scan
  (`ScanReport.leftovers`, `Vault.recover`).
- A part that goes to a new note is on the disk there before it leaves the first one. An undo puts the new note in the
  trash, unless somebody wrote in it since, and the undo of that makes it again.
- A change of many notes writes a plan first. `Vault.unfinished` tells of one that was cut,
  `Vault.finish` ends it and `Vault.forget` leaves it. The tests cut each kind of change before and
  after each of its writes.
- An import and a delivery come whole or not at all, also when they are stopped or cut. What moves is removed where
  it was once its copy is on the disk.
- A delivery follows no link, opens no device and no pipe, and refuses an attachment of more than
  `LARGEST_ATTACHMENT` bytes. A long file is copied by pieces.
- `take_back` leaves what was changed since it came.
- Nothing is read or written through a link that leaves the vault, unless `OutsideLinks` allows
  reading.
- On Windows a name with a sign that it refuses is refused before anything is opened: `a\..\..\b.md` would leave the
  vault, `a.md:b` would hide in another file, and `nul.md` is a device.

- A file that a note names without a link is no orphan. When in doubt it counts as used.
- A move writes the new path in a `src` or a `href` when it can be read in one way only: between quotes,
  in a whole tag, with nothing left to decode, and outside code, comments, `<script>` and `<style>`. What
  is around the path stays. The others are left and counted in `Rewritten.lost`.

A file system that cannot exchange two files leaves a short moment in which what another program
writes goes unseen. So does a program that keeps the old file open and writes to it later.

## On the disk

- `vault.bin` and the plans (`unfinished-...`) are in the folder `VaultOptions.cache`. The cache is not
  that of the Rust version, which makes its own again. A plan has the rights 0600: that of a merge
  holds the merged text until it ends.
- `.trash/` in the vault has what was thrown away, and `.trash/import-...` what is being copied. Its file
  `.focus-copying` is locked meanwhile: `clear_cut_copies` removes a folder of a copy that was cut, and no other.
- A `NoteId` is kept by the cache, and one whose note is gone is not used again. Without its cache a
  vault counts from 0: what keeps a `NoteId` elsewhere has to keep the path too.

The package needs `.Env` because `walk` and `watch` declare it: `walk` can read the ignore file of git
of the user. This package asks for no ignore file and reads no variable. The folder of the system
trash is given by the caller (`VaultOptions.desktop`).

## Why not `yaml` and `md`

`yaml` refuses the whole text at a fault, and a note has to give the properties that can be read.
`md` has no wiki links, tags or directives of mdBook. One pass here gives all that a vault needs, with
its place in the source.

## What differs from the Rust version

Links and names:
- A link leads to the file whose case it has, before one that differs by case. A file named whole is
  found before a note whose extension is left out.
- Names are folded without their context: a final sigma is a sigma.
- A line with an opening `%%` at its end lists its links and tags once, and not twice.
- Tags are read to 32 levels. A comment after a value of a property is no part of it.
- A pattern that is no glob is taken as it is written.
- A picture inside a link, `[![](badge.png)](page.md)`, is a link too: it was an orphan, and a move broke it.
- HTML, canvas cards and properties keep the files that they name from being orphans, and a move changes
  `src` and `href`. A `<pre>` counts, and `<style>` too: `url(…)` names a file.

Changes:
- A note stays a note when it is renamed, and a canvas a canvas.
- A link or a tag that cannot be written safely is told and left.
- A merge tells which properties it drops, and keeps the note while a link still needs it.
- `finish` and `recover` are new.
- A part of a note goes to a new note with its links, its pictures, its footnotes and its named addresses in order, and
  the links of other notes and of canvases to its headings and blocks follow it. The Rust version moved the text as it
  was, and the links in it broke when the folder was another. The part can be the section with the caret, the name comes
  from its heading or its first words, and one undo takes back both notes. Adding to a note that is there, which the
  Rust version offered in the same place, is not here.
- Replacing words in many notes is one change, with a plan and an `Undo` as the others have. A property
  whose name, number or date would change stays, and one whose new text needs quotes gets them.
- A tidying moves a file that changed since the plan. Only duplicates are compared again before one goes
  to the trash.
- The name of a pasted file is cleaned. The number of an imported one starts at 1.
- The settings of Obsidian are read when somebody asks, and not watched.

Scan:
- A folder that cannot be read keeps its notes in the list, and is told.
- A note that another program moved keeps its id by its text, and its versions follow it, also when
  Focus was closed. `ScanReport.unfollowed` tells why when they could not.

Compared on 9,005 texts, 3,005 of public documentation and 6,000 made up: the only differences are 498
links and 4 tags that the Rust version lists twice, for the `%%` above. No text among them has a comment
after a value. The speed was not compared.

## Tests of the Rust version that are not here

- Those of the folders and of the settings: `focus.settings` has them.
- That of the trust in a vault. `focus.settings` holds the list, `survey` tells what a vault brings, and
  `Vault.root` gives the real path to look for in the list. Nobody asks the question yet.
- The one on a copy of a private vault.
- The trash of Windows, which is not ported.
- Its table of folded letters, and the format of its cache: neither exists here.

No test puts a file in a real system trash: they use a file system in memory with a second disk.
