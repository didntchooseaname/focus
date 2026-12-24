# `focus.view.settings`

The settings, over the note: the pages on the left, the settings of one on the right, and a field that looks through all of them.

- `line.blood`: what each line says, holds and can do, made ready from the rows of `focus.settings`. There is no list of settings here: a new one shows as soon as it is declared.
- `panel.blood`: `Panel`, what the reader does (`Msg`) and what the panel wishes for (`Wish`).
- `facts.blood`: what the settings show that is not a setting (`Facts`). What can be asked for there (`Task`) and the answers (`News`) are of `focus.clerk`, which does most of it. `asking.blood`: what the answers change.
- `prose.blood`: the texts that are written at length, each in a small page of `focus.page`.
- `extra.blood`, `provider.blood`, `meaning.blood`, `repository.blood`: the lines made of them. `meaning.blood` has the key of
  the online service of the search by meaning, what was sent today, and the buttons that stop it and discard its index.
- `drafts.blood`: the forms, which hold what is typed until it is saved. `servers.blood`: the servers of the assistant, and their form. `actions.blood`: its actions, in the same way.
- `shortcuts.blood`: the keys of the commands (`Facts.commands`), and how the reader gives them others.
- `view.blood`: the drawing, and `Spot.id`, the box of what takes the keyboard.

## For the window

    let wishes = panel.show(.General, settings, vault, m)
    let wishes = panel.update(msg, mut settings, mut vault, m)
    panel.facts.notes = .Some(count); panel.refresh(settings, vault, m)
    let wishes = panel.hear(news, mut settings, mut vault, m)
    let written = panel.settle(window, size, m)
    for said in move written { grant(panel.update(move said, mut settings, mut vault, m)) }
    v.scope("settings", { move one => .Settings(one) }) { mut v => focus.view.settings.panel(mut v, t, m, "panel", panel) }

The values stay with the window. `update` changes them, and they are to be used at once: `Save` only asks to write them down, and comes with each key while a text is typed, so the window may wait for a pause. `refresh` is for what changes them elsewhere: another window, another vault, another language.

Wishes are granted in their order: a key is kept before the test that needs it. `News.Did` tells how a `Task` goes; three tasks have an answer of their own, and their line waits for it. All that `Clerk.news` gives goes to `hear`, whose wishes are granted like those of `update`.

`settle` lays out the texts that are written at length, with the fonts of the window, and comes after each message while the settings show. What the reader typed in one is known there and not before: it is a message to update the panel with.

For a screen reader, `on_text` gives the page of the text that has the keyboard: it is told as a document, like a note.

When another vault opens, write its folder in `facts.root`, call `refresh`, and then `Clerk.survey`: `refresh` forgets what was said of the last vault, what still ran for it and what `Undo` would have put back in it.

## Secrets

The panel asks where a secret is (`Look`), never what it is. What is typed is in one `SecretField`, which draws marks. It leaves in `Keep`, once its field is left or the settings close, and is nowhere afterwards. Escape empties the field. While the models are off, nothing is asked about their keys.

A keyring that does not let a secret go is told under its field (`News.NotForgotten`), with where the secret still is.

## An exported file

`News.Document` has the text of a file that was chosen. Each value goes through the rules of one that is typed, and the line says how many were taken and names those that were not. `Undo` puts back all the settings from before, and leaves alone what is none: the vaults that were opened, the notes that were read. It is gone once another setting changes, or a secret is typed.

## Servers

A server is a line, the fields of its secrets under it, and its form while it is changed. Nothing of a form is a setting before it is saved, and it stays while another page shows or the settings are closed. Several can be open.

The form takes the names of the variables, never their values: what follows an `=` is taken away at once, from the field and from what it can undo. Each value is then typed in a field of its own, like a key, and leaves in `Keep` as `Secret.ServerVariable`. A server that gets another name takes its values with it (`Move`, before `Save`); one that is removed, or a variable that is, asks to `Forget` them. When a `Move` fails, the value is still under the old name, and `News.NotKept` for the new one tells the reader to type it again.

`CheckServer` carries the whole server, so that who starts it needs no settings; its values are to be read where `Keep` put them, and in the server itself when the file still holds one in clear. The answer names the server, and is dropped if it was changed or put aside since. The tools it brings become switches in the form. The list that is typed and the switches are one and the same.

## Actions

The list has the actions of the reader first, then those of Focus. The settings keep only what is of the reader: an action of Focus is there once it is changed or put aside, with its name and its description as keys of messages as long as they read as Focus writes them, and it leaves when it is again as Focus has it. Each change of the list can be undone, except a switch, which undoes itself.

`Task.ExportActions` writes what the settings keep, and `Task.ImportActions` brings the text of a file in `News.Actions`. The window asks for the path of both. An action that comes with the name of another one replaces it.

## Shortcuts

`Command.strokes` says which keys a command has with what the reader chose. The window makes its bindings with it, so that the page never shows other keys than those that work.

While a command listens, its box hears every key before the bindings of the window (`View.on_input`), except those that the shell of the toolkit keeps for itself: on Linux Ctrl+Q and F11, which are therefore `Hold.Fixed`. A press with Shift has two names, what the key writes with it and without it (`InputEvent.base`): the letter or the digit is kept, and the keys of another command are known by either.

## What is typed

A value is used as soon as its setting takes it. One that is refused is not kept: the field says why once the reader presses Enter or leaves it, not while a number is half written. Escape puts back what the setting holds, then empties the filter, then closes.

The instructions and the prompt of an action wrap, undo and take in the clipboard like a note, for their box is a page of `focus.page`. It grows with its text up to sixteen lines, then scrolls. What several values are written in, one on each line, stays a list of fields (`focus.kit.lines`).

## The keyboard

Up and Down go from one page or control to the next, Right goes from the pages into the page, Left and Right choose among a few words, Enter opens a menu. Ctrl+F goes to the filter, Ctrl+Z takes back the last reset. Tab goes through everything, also out of a text. Up and Down go through the lines of a text, and out of it at its ends.

## What differs from the Rust version

- The font of the source and "Edit in place" do not show: a note has one page, which is written in where it is read. The file keeps both.
- A reset can be undone, by a button and by Ctrl+Z, until another setting changes.
- Up and Down go from one control to the next. They only went through the pages, and Tab through the rest.
- What is wrong with a value is told once the field is left, and not after the first digit of a number.
- Escape in a field puts back what the setting holds.
- The filter takes its words in any order, and looks in the names of the choices and of the pages too. The pages that have nothing are dimmed.
- Ctrl+F goes to the filter, and so does what is typed when the settings open.
- A key of a provider can be removed from here. Only a token could.
- A key says where it is under its field, and is told when the address would let others read it. A test speaks for the address that it tried, and no longer once the address changes.
- The models that a test found are in a menu, all of them. Forty were buttons.
- What cannot be undone is still pressed twice, but Escape or anything else forgets the first press. It stayed armed.
- "Reset positions" asks to forget the positions of the graph, as it says. It put the settings of the graph back.
- An import can be undone, and names the settings that it did not take. It gave their number.
- An import starts nothing. A server of the assistant is a program, and comes in switched off unless the same one
  was there, which stays as it was. The synchronization stays off when the repository is another one. The result
  names what is off, and says how to switch it on. Both were taken as the file had them.
- An import does not change the address of a provider, where its key would go. The result names the address that
  the file has. It was taken, and the next question sent the key there.
- An import does not choose the online service of the search by meaning, its address or its model, and names what the file
  has. It never turns such a service on, and turns it off when it would let more of the notes leave.
- The settings that a secret was taken out of are named after an export.
- A file that cannot be read says why. "This is not a Focus settings file" was said of it too.
- Something else than a key or a token is refused as it is typed. One that is in the keyring, a file or the environment
  is told with its place. It was sent to the server.
- A test that fails shows what the provider says about it, under the words of Focus.
- A key that the keyring does not remove is told. Nothing was said, and it was still there.
- A setting that cannot be changed now can still be read: only its control is dimmed.
- In a small window, a control goes under its text instead of squeezing it.
- In a window less than 680 points wide, the pages are listed by their signs, and nothing is wider than its page.
- A result has a sign, and not only a color.
- An empty field shows what is used in its place: the address of the provider, its usual model.
- A path that is too long is cut after a folder.
- The keys of a command are pressed to change them. After a refusal, the next keys are listened to at once.
- A command can be left without keys. They could only be taken by another one.
- A change of keys is undone like a reset, also when it took them from another command.
- Keys that two commands have, after an import for instance, are told.
- Keys are compared as presses and not as texts. A command that gets its own keys back is no longer changed. With Shift, either symbol of the key counts, whatever the layout.
- The form of a server stands under it, what is wrong is told at its field, and Enter saves. It stood under the whole list, and the reason at its end.
- What is typed in the form of a server stays when another one is opened. It was dropped.
- The value of a variable is typed in a field that hides it. It was in clear, in one text with the names.
- The tools that a check found say what they do. They had their name alone.
- Removing a server takes two presses, because the values of its variables cannot be brought back. It took one.
- "Every tool asks first" is said of a server without allowed tools. "All tools allowed" was said, and the code asked: `requires_confirmation` in `focus-ai/src/mcp/mod.rs:160`, used by `host.rs:47` and `host.rs:83`, and tested in `focus-ai/tests/mcp.rs:376` (`mock__fail`, which the list leaves out).
- A copy, a deletion, a change or an import of actions can be undone. None could.
- The form of an action stands under it, says what is wrong at its field, and stays when another one is opened. Several can be open.
- A changed action keeps its place in the list. It went to the end.
- A variable that does not exist is told while the prompt is typed, and in the list.
- An import of actions names the ones that it left out. It gave their number.
- What looks like a secret in a prompt is not in the exported file, and the action is named. The file is offered only when there is something to put in it: an empty one could be written, and could not be read back.
- An argument that holds a quote reads back as it was. It lost it when the server was changed.
- The instructions have the width of the page and are undone in their box, with Ctrl+Z.
- The bar that shows how far a page is scrolled can be dragged. There was none.
