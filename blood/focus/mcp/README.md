# focus.mcp

The program `focus-mcp`: a vault of notes for a client of the Model Context Protocol. `focus.tools` has the
tools, `focus.link` the talk with the window. Here are the command line, the protocol and what starts them.

- `command.blood`: the options. `setting.blood` joins them with the settings of Focus: what may be written,
  where the engagements are, what is left out, where the past versions go.
- `trust.blood`: what a vault brings that the user has to look at first: links that lead out of it, plugins.
- `main.blood`: opens the vault, serves it, and takes in what other programs change meanwhile.
- `protocol/`: `Server.listen` reads the lines, `Server.work` answers those that need the vault, 16 at a
  time. `message.blood` has every record of the protocol, `version.blood` its versions.
- `catalog/`: the notes as resources, the actions of the assistant as prompts.
- `window.blood`: the layer that asks the open window, `focus.tools.Window.AtSocket`.

## What it promises

- Standard output holds answers alone, one per line. What the user has to know goes to standard error.
- It writes only with `--write`, and never in a vault that Focus does not trust when that vault has links out
  of it or plugins.
- Without `--reveal-secrets`, the lists, the resources and the prompts pass through the same guard as the tools.
- A line has 16 MiB at most. A longer one ends the conversation, since where the next one starts is not sure.
- 16 calls run at most. One more is refused, and so is an id that is in progress.
- A call that the client gives up has no answer.
- It ends with its input, after the last answer: code 0. Code 1 is a vault that does not open, 2 a command
  that is not understood.

## What differs from the Rust version

- `initialize` and the list of the tools are answered before the vault is read. Only what needs the notes waits.
- The folders that the settings of Focus leave out are left out here too.
- `readOnlyHint` is false for `ops_report_build` when it may write a file.
- The date in a prompt is the one of the machine, not the one of UTC.
- A cursor that is not one is refused, as the protocol asks, rather than read as the first page.
- `"jsonrpc":"2.0"` is required, and an id is a text or a whole number.

`fixtures/` holds conversations: `> ` before what goes in, `< ` before what comes out.
