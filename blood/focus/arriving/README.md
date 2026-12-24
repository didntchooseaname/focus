# focus.arriving

What comes to Focus from outside its window: the command line, what another launch gives, `obsidian://` addresses,
and a line that a terminal adds to a note.

- `launch.blood`: `read_launch(args, folder, version)`, the command line as one value, or the words that refuse it.
- `route.blood`: `Route.of(paths, known)`, the vault that the files and folders belong to, and what is left out.
- `address.blood`, `parameters.blood`: `Address.read(text)`, what an address asks for.
- `here.blood`: `Address.home(open, known)`, the vault that it is for.
- `goal.blood`, `wanted.blood`: `Address.goal(snapshot, here)`, what the window does with it.
- `plan.blood`, `put.blood`: `Wanted.plan(source, copied)`, the text of the note afterwards, and `Plan.order()`.
- `capture.blood`: `capture(source, folders, now)`, for `focus capture`.
- `habits.blood`: what the settings mean for a vault and for a captured line. The window uses the same functions.

## An address, from the link to the note

```blood
let address = Address.read(text)?                          // a Refusal says why not
match address.home(open, known)? {
    .There(root) => // ask whether to open this vault, then go on with the same address
    .Here => match reader.read { s => try address.goal(s, here) }? {
        .Vault => .., .Note { note, line, tab } => .., .File(path) => .., .Search(words) => ..
        .Ask(wanted) => {
            // the text of `wanted.source`, and what was copied when `wanted.takes_clipboard()`
            let plan = wanted.plan(source, copied)?
            // show the plan; on a yes: hands.desk.ask(plan.order())
        }
    }
}
```

`known` has the real paths of the vaults that were opened. Read again when the question was up for long: the desk
refuses a plan whose note changed, and an address can be followed a second time.

## What an address cannot do

An address may come from a page of the web, so it is read as one from an enemy.

- It writes nothing: each note that it makes or changes is a `Wanted`, and the reader is asked.
- It names no file out of the vault, none that is hidden, and none with characters that do not show or that turn the
  text around. A link that leads out of the vault is refused by the vault when the note is made.
- It is not called back (`x-success`, `x-error`): what is in the vault would leave it.
- A file that is no note is shown in the tree. No program opens it.
- It has 64 KiB at most, and a path 1 KiB.

## The exit codes of `focus capture`

0 when the line is written. 2 when nothing was tried: no text, a text that is too long or is none, no vault. 1 when
it was tried and did not work.

## What differs from the Rust version

- An address that makes a note without a text asks too. A page could make as many empty notes as it wanted.
- An address for a new note without a name makes one each time. It opened the last one that had no name.
- Hidden files are refused, and names with characters that do not show. A page could ask for a note in `.obsidian`.
- A file that is no note is found, and shown in the tree. It was not found.
- An address for another vault that Focus knows leads to it. It was refused.
- An address with nothing copied is refused. It wrote an empty text.
- A heading in a block of code is not taken for one.
- What is there keeps its empty lines and its line ends: only lines are added.
- Properties that the note keeps although the text has other values are told.
- When the window does not answer a capture in time, the terminal does not write the line itself: it would be there
  twice. It says to look in the note.
- A line that is captured without a window looks at the note and its template only, not at the whole vault, and tries
  again when another program writes the note at the same time.
- The folders that a window cannot show and the files that are not there are told. They were dropped.
- `focus capture` takes words without quotes, and `focus --capture` still works.
- `file://` addresses open as files.

## Tests

In memory, and in folders of the test for links, sockets and the vault of a capture. Addresses made of random pieces
are read, and lead nowhere without a vault.
