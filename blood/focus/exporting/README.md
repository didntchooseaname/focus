# focus.exporting

Writes an engagement for SysReptor for a window, which asks and never waits. `focus.sysreptor` makes the
archive; this package reads the engagement again from the disk, has the archive made and saves it in the
folder `SysReptor` of the engagement. Nothing is sent anywhere.

```blood
let e = Exporter.new()?
fork { e.serve() }                    // until e.close(); what was asked before that is done
e.export(folder, options)             // save the notes first
for news in e.news() { .. }           // when e.descriptor() can be read
```

`Failure.Note` names the note to correct. What an `UnknownValue` holds may be a secret in the wrong place:
do not show it.

## What differs from the Rust version

- The engagement is read from the disk for each export, and not as it was when the window opened it.
- A note that stops the export is named.
