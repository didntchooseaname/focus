# `focus.view.bookmarks`

The notes that the reader marked, and those that were read last. It follows the rule of `focus/view/README.md`.

## Using it

The settings of the vault hold the two lists. The panel shows them, and asks to keep what it changes.

1. `Panel.set_lists(bookmarks, recent)` at the start and whenever the settings change: after `VaultSettings.visit`, or when a message put them back. Without bookmarks in the settings, give those of Obsidian.
2. `Panel.resize(height, density)`, then `look(snapshot)` whenever `is_stale()` says so. It gives wishes: a note that went elsewhere is followed there, whoever moved it. `vault_changed()` makes it stale.
3. `Panel.moved(from, to)` after Focus moved a file that is no note, or a folder.
4. `Panel.toggle(path, m)` for `Wish.Bookmark` of the panel of the files, and `is_marked(path)` for the words of a menu.
5. `panel` draws it in its place, and `over` draws its menu, last in the root of the window.

| Wish | What the window does |
|---|---|
| `Open(opening)` | shows the note |
| `OpenSystem(path)` | opens a file that is no note |
| `Keep(paths)` | writes the list in the settings of the vault |
| `Copy(text)` | the clipboard |
| `Say(notice)` | a message at the foot of the window; its `undo` goes to `Panel.take_back` |
| `Attend(spot)` | the keyboard, at `Spot.id` |

## Files

- `entries.blood`: the lists, and where each file is now.
- `panel.blood`: the state, the messages, the wishes.
- `deeds.blood`: the menu and the keyboard.
- `view.blood`: the drawing.

## What differs from the Rust version

- A bookmark whose file is gone stays, in a paler ink, and says so when it is opened: a synchronization or another branch can bring the file back. It was removed at once.
- What is removed or cleared comes back from the message that says so.
- Bookmarks change places with Alt and the arrows, or by hand.
- Each entry has a menu: a new tab, its path, its place, the bookmarks. The recent notes can be cleared, or taken out one by one with Delete. Delete did nothing in this panel.
- Two files of the same name show their folders.
- Left, Right and Space fold a list, and its head can have the keyboard.
- The middle button opens in a new tab, as Ctrl with a click or Enter does.
- A note that another program moved keeps its bookmark.
- The rows are one stop of Tab.
