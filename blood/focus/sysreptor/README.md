# focus.sysreptor

An engagement of `focus.ops` as a project that [SysReptor](https://docs.sysreptor.com) imports: the
report, the findings, the screenshots and the design that prints them. Nothing is sent: the export is
an archive in the folder of the engagement.

```blood
let archive = focus.sysreptor.export_project(engagement, ExportOptions { author })?
let path = archive.save(engagement.folder)?
```

`archive.summary` has what is left out and what is written in another way.

- `source.blood`: reads the notes and hides the secrets. It is the only file that sees a text as it is.
- `finding.blood`, `report.blood`: fill the fields of a finding and of the report.
- `text.blood`: the text of a note for SysReptor. `images.blood`: the images that it shows.
- `design.blood`: the design, and the identifiers. `summary.blood`: what the export tells of itself.
- `export.blood`: the project and its archive.

## What it promises

- Every text that leaves goes through `Veil` when it is read, so a new field cannot forget to. The
  value of a proof or of a credential is hidden whatever its form. `focus.ops.Mask` says what is a
  secret elsewhere, and an engagement whose secrets cannot be read is not exported.
- What is not in the archive is in `Summary.left_out`, with its note. Variables are never exported.
- An image comes from the folder of the engagement or not at all: symbolic links are followed first.
  It is at most 25 MiB, and starts as a file of its kind does.
- The files are for their owner alone, even in the place of one that others could read.
- The same engagement gives the same bytes on the same day, and the identifiers never change.
- No name in a note takes a file out of its folder.

## How a text changes

`focus.md` reads it, and only the places of the tree that need it are written again: `![[shot.png]]`,
`![](../Evidence/shot.png)` and `<img>` show the image of the project, a link to a note is its words,
an embedded note and a `%%comment%%` go. Code stays as it is, but in a quote a comment is removed from
code too: `focus.md` says what a comment is, so what the page hides is not exported.

## What differs from the Rust version

Better here:

- The secrets are hidden in all that comes from the notes. There, the techniques, the weaknesses, the
  vector, the services and the captures of proofs were written as they are.
- An address in the references keeps its parentheses, and `**Vendor** bulletin` its stars.
- An image is found whatever the case of its name in `![[name]]`, the nearest one first.
- `<img>` in a note is attached. An indented comment is removed even where it looks like code.
- The names of the exported files have nothing of what the note could put in them to leave the folder.
- Code that shows `[[a link]]`, `![[a file]]` or `%%` is exported as it is written.
- A note that cannot be read is in the summary, and its count of hidden secrets is the one of the archive.

Different, and of no matter:

- `[[Note#Part]]` reads `Note > Part`.
- The exported files are private even when their secrets are hidden.

## Where the design comes from

`design.blood` follows the formats `projects/v2` and `projecttypes/v2` of SysReptor. The list of its
weaknesses ends at `CWE-1434`; `focus.ops` knows later ones, which would make the import fail.
