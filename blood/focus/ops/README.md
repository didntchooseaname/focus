# focus.ops

Engagements of a penetration tester, kept as Markdown notes in a folder: hosts, findings, credentials,
journal, evidence and exams, and the report made of them. The notes are the only store.

- `engagement.blood`, `hosts.blood`, `findings.blood`, `loot.blood`, `journal.blood`, `proofs.blood`,
  `targets.blood`: the records, and what changes them. `overview.blood` counts them,
  `relations.blood` links them, `evidence.blood` names the files.
- `note/`: how a note holds a record. `front.blood` changes its properties one by one. `record.blood` and
  `table.blood` have `FrontRecord` and `TableRow`, the derives that read and write a record as properties
  or as a row; `named.blood` the names of a choice. `sections.blood`, `line.blood`, `files.blood`: the
  text under a heading, the lines, the notes on the disk.
- `scan/`: what nmap (XML, grepable, normal) and Burp write. `markup.blood` reads their XML, `nmap.blood`
  and `burp.blood` what it says, `html.blood` turns the text of an issue into Markdown.
- `command/`: the `$TARGET` of a command and its value. `values_in` gives those of the code of a note. `snippets.blood` finds the commands of a note,
  `interface.blood` the address of `tun0`.
- `cvss.blood`, `cwe.blood`: the scores of CVSS 3.1 and 4.0, and the names of the weaknesses.
- `checklist.blood`, `exam.blood`, `timer.blood`: the steps, the points and the time.
- `report.blood`: the report as blocks, and as a note.

`data/` has the CWE list and the licences of the data, `templates/` the notes that a new engagement
starts from. The code has its own copy of both, as a program cannot embed a file; a test compares them.

## What it promises

- What a person typed stays. A change writes the property or the row that it is about, and leaves the
  rest of the note byte for byte: unknown keys, comments, more columns, rows that say nothing here.
  `fixtures/engagement` is a folder of the Rust version: it reads the same, and an edit that is undone
  gives back its bytes.
- A note that cannot be read is told in `Notes.unreadable`, with the reason. It is never counted as
  absent, and nothing is written over it.
- Before a note changes, `Past` keeps it: `Past.InHistory` in the history of the vault.
- The CVSS scores are those of the reference calculators: the 700 vectors of `fixtures/` are a test.
- No scan or list stops the program: they have a limit of size and of depth, their XML declares no
  entity, and what they say goes into notes as text that is neither markup nor a link.
- A report that hides secrets hides the credentials, the proofs and the secret variables everywhere in
  it, and what has the form of a secret. One of less than four characters is hidden in its own column
  only. The report fails when a note that may have secrets cannot be read.

## Choices

- The package `yaml` is not used: it refuses the properties that people type by hand, or loses a part of
  them. `front.blood` reads every note and gives back what it did not understand.
- A CVSS 4.0 score is computed with the steps of the reference calculator, in floating point. Exact
  fractions round 522 of the 104,976 base vectors the other way.
- `interface_address` asks the system through `Interfaces`, a foreign service that `main` provides. It
  finds nothing on Windows.

## What differs from the Rust version

- `\r` in quotes was read as `r`, and a key with a `:` was cut. A value in a form that is not
  understood, like `client: [ACME] corp`, was deleted at the next change. Both stay.
- Changing a list lost its comments and its style, and a closing `...` became `---`.
- Numbers are written without quotes, so that a base can sort on them. Both forms are read.
- A host whose note had the name of another one took its place. It gets a name of its own.
- A quick scan erased the products and the versions of a full one. What a scan does not say stays.
- A paragraph between `## Services` and its table led to a second table.
- A note with a proof stays readable by its owner only.
- Saving an engagement put back old values over what was typed since. Each change reads the note again.
- The report left the end of a secret readable when another one was its start, and hid nothing in the
  scope or in the variables.
- A block of code that a list or a quote ends before its fence ran over the rest of the note, and an
  underlined heading was no heading for the commands below it.
- A loop, a condition or a function over several lines is one command. Each of its lines was one, `done` too.
- `nmap --reason` put its column in the name of the service.
- Importing the same issues of Burp again does not make a second finding when the note of the first has
  a severity that is not one. The same IPv6 address written in two ways is one target.
- A start of formula in the CSV of the journal has a `'` before it.
- On screen, `$PASS` is hidden only when hiding is asked for.
- A report that shows secrets can be read by its owner only, even without its table of credentials.
- `contents_of` reads each note of an engagement once for all that a window shows of it.
