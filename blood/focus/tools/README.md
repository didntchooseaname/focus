# focus.tools

What a program may do with a vault on behalf of a model: 42 tools, with the names, the arguments and the
answers of the version in Rust. `focus.mcp` offers them to another program, and the assistant of the
window can offer the same.

```blood
let guard = Guard.new(root, .Some("Engagements"), .Hidden)?
let tools = Tools.new(vault.reader(), index, guard, Options { families: [.Notes, .Vault], access: .Read })
tools.offered()                                        // the name, the words and the schema of each
tools.call("read_note", r#"{"path":"Plan.md"}"#, cancel)?   // the answer, or a `Fault` that says what to do next
```

## Adding a tool

A tool is a record with `@derive(Arguments)` and a variant of `Call`. Its `@Arguments(about: ..)` is
what the model reads, that of a field describes the argument, and the types make both the schema and
the parser: they cannot disagree. `@Calls(family: .., access: ..)` says where it is offered and whether it
writes. What it `needs` says what it can do: a tool that reads has no `Keeper`.

- `calls.blood`, `arguments.blood`, `schema.blood`, `values.blood`: the two derives and what an argument
  can be. `fault.blood`: the refusals.
- `read/`, `write/`, `engagements/`, `window.blood`: the tools. `shown.blood`: the notes as the tools show
  them, for a program that offers them in another way.
- `rules.blood`: the etags, the dry runs and the keys that make a retry harmless.
- `services.blood`: what the program around has to give: `Keeper` (changes the vault), `Approval` (asks the
  user) and `Window`. A layer may hand their arguments to another task.
- `fixtures/`: what each tool answers in a small vault. A test calls them again.

## What stays hidden

`guard.blood` decides, `lens.blood` reads through it.

- A note of an engagement is read with its secrets masked, and what is in `Loot/` is not there at all,
  unless the user asked for the secrets in clear.
- A link shows no more than what it leads to.
- A search reads the masked text and the masked title: it finds no secret, not even a piece of one, and leaves
  none out, with a word, a regular expression or a path. The notes with a close name, offered when a path is
  wrong, are found by their path only.
- A change cannot touch what is hidden, and its preview compares the masked texts.
- The etag of a masked note has a key that changes each run: one that did not would let a short secret be guessed.
- When the secrets of an engagement cannot be read, its notes are not shown.

One limit: the name of a file is not masked, as the tools need it. Keep secrets out of the names of the notes.
A note that is reached by a link inside the vault has its title masked where it shows, and can be found by it.

## Where nothing goes out

A path is from the root of the vault, without `..`, and no link takes it elsewhere. On Windows it may have `\` between
its names, and the folder of the engagements is guarded whatever the case that it is written in. `export_note` writes
in one folder, and never over a file. The package has neither `.Process` nor `.Net`: a tool can run no
program and reach no network.

## What differs from the Rust version

- What is above on searches, titles, etags, previews and links was open there.
- A note of an engagement cannot be renamed out of it, where its secrets would be in clear.
- An engagement, a host or a finding that cannot be read is told, where it was left out in silence.
- A note with Windows line ends keeps them when something is added to it.
- In an exported page, a link or a picture leads from the page that is written, whatever note its words come from.
- `export_note` writes a PDF itself. It starts no browser for it, since a tool can run no program.
- `export_note` tells what is missing in the file: pictures, notes, letters that no font has.
- When the version that a write replaces could not be kept, the answer says it.
