# `focus.view.import`

The card that brings a page, a text, a folder, an archive or an export of Notion into the vault. The work is in `focus.transfer`.

- `Panel.open(into, home)` opens it for a folder of the vault, and `Panel.choose(path)` gives it a source: what the system answered, or a file that was dropped on the window.
- `Panel.update(msg, m)` answers with what it wishes. `Look`, `Aim` and `Bring` are the functions of `Porter` with these names, and the number that they give goes to `Panel.asked`. `Stop` is `Porter.halt`, `Forget` is `Porter.forget`.
- `Panel.hear(news, m)` takes every news of the porter, and lets go of those of other errands.
- `Panel.resize(window)` gives the size of the window, `over` draws the card, `Spot.id` tells where the keyboard goes.

Nothing is written in the vault before the reader has seen what is in the source and where it goes. `Import` brings what is on the card and nothing else: another path has to be read first, with Enter or its button. An import goes on when the card is closed, and is told in a message at the end.

## What differs from the Rust version

- The source is read when the reader has written its path, not at each letter.
- A file and a folder can be chosen in the window of the system. The path can start with `~`.
- What is left out comes first in the list, all of it, with the reason. The Rust one showed six.
- The files that would come are in the list, up to two hundred.
- An import tells how far it is, can be stopped, and then leaves nothing in the vault.
- A folder that is not good is told beside its field, and what was read is kept.
- When it is done, a button shows it in the vault.
