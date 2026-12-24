# `focus.view.bases`

The table of a base: a `.base` file in a tab of its own, or a block of a note in its page. `focus.tabling` makes the table beside the window, and this draws it. It follows the rule of `focus/view/README.md`.

## Using it

1. `Panel.new(seat, subject, view)` with a number of its own for each table, then `resize(size, density, m)` and `know(types)` with what the vault says that properties hold.
2. When the panel is in sight and `is_stale()`, grant what `ask()` wishes. `vault_changed()` makes it stale.
3. `panel` draws it in its place, and `over` draws its menus, last in the root of the window. When its tab opens, give the keyboard to `Spot.Rows.id(place)`.
4. Give each `focus.tabling.News.Table` to the panel whose `seat()` it names, with `take`. Call `Tabling.leave(seat)` when the panel closes.
5. Grant each `Wish`:

| Wish | What the window does |
|---|---|
| `Make(question)` | `focus.tabling.Tabling.ask`, then `wait_for(number)` |
| `Open(opening)` | shows the note |
| `OpenFile { path, place }` | shows a file that is no note |
| `Browse(address)` | the browser |
| `Act(act)` | `SetProperty` or `WriteBase`, for the file of an embed too, then `acted(act, outcome, m)` |
| `Rewrite { seen, text }` | nothing: `Blocks` writes it in the page |
| `ShowCode` | the keyboard, for the page: the caret is in the code of the block |
| `Copy(text)` | the clipboard |
| `Say(words)` | a message at the foot of the window |
| `Attend(spot)` | the keyboard, at `Spot.id` |

The pictures of the cards come from the gallery of the window, at a seat that no other panel has. After each update of a table that shows, `tend_covers(place)` says what it wants, and `CoverWish.grant` asks for it. `take_cover(news, window)` takes in each news of the gallery, and `rest_covers(window)` gives the pictures back when the table closes or does not show.

### The tables in a note

`Blocks` keeps the tables of one page: those of its ```base blocks, and of the files that it shows with `![[Films.base#Best]]`. The page gives a room to each: `Page.set_rooms`, with `focus.view.bases.BLOCK` and `EMBED` among the names.

1. After `Page.settle`, call `follow(note, mut page, density, m, mut last)`. When it says `Changed`, settle the page again. `last` is the number of the last table of the window, that of a file or of a block.
2. Then grant what `ask(page)` wishes: an `Asked` is a wish and the `seat` of its table.
3. Paint the page with `focus.page.housing_page`, and draw `block` in its closure, in a `View.scope` with the key `BLOCK`. Draw `blocks_over` last in the root of the window.
4. `update(mut page, msg, m)` does what the reader did, and gives the wishes that are left. `with(seat, m, body)` gives a table its answers: `wait_for`, `take`, `acted`. `each` reaches all of them, for `vault_changed`, `know` and the pictures.
5. `place(seat, spot, page, at)` is where `Attend` gives the keyboard. `seats()` are the tables that are there, and `ended()` those that went with their block.

## Files

- `panel.blood`: the state, the messages, the wishes, and what the owner tells the panel.
- `lines.blood`: the lines that show and the size of the cards.
- `widths.blood`: the widths of the columns, by their longest cell and the room.
- `across.blood`: the columns along a line, the first of which stays.
- `update.blood`: the pointer and the keys.
- `cells.blood`: what a cell leads to, and writing in it. `focus.view.props` reads what is typed.
- `views.blood`: the order, the columns and the widths, in the base too.
- `menus.blood`: the menus.
- `blocks.blood`: the tables of the blocks of a note.
- `covers.blood`: the pictures of the cards near the window.
- `view.blood` and `words.blood`: the drawing, and what is said.

## What it writes

- A cell writes one property of its note, through `focus.core.Vault.set_property`: the note is left alone when it has another value than the one that shows.
- A view writes the lines of what the reader changed in it, and nothing else of the file: `focus.bases.with_change`. A base written in a way that has no such lines keeps its text, and the change is for this window, which says so.
- Nothing is written by a formula, and nothing when the reader only looks.

## What differs from the Rust version

- A table can be changed: the order, the columns, their widths, the groups and the summaries, with an undo.
- A cell can be written in, by the type of its property, and a box can be checked.
- A `.base` file has a page of its own, with its views beside one another, and a filter that is not kept.
- A column without a width of its own is as wide as its longest cell, at most 40 % of the room while others want some, and what is left goes to the columns with words. The edge that is dragged stays under the pointer, and those after it follow.
- A cell is one line, with an ellipsis where its room ends.
- The columns that do not fit slide under the first one, and only the rows in sight are drawn.
- The whole table has the keyboard: cells, heads, groups and menus. A screen reader hears the column and the value.
- The table of a block can be changed too: the change is written in the code of the block, in the page, and an undo of the page takes it back. Its code shows with a button, or when the caret goes there, and the table under it follows what is typed.
- A `.base` file that a note embeds shows its table there, with the view that the embed names. A change of the view is written in that file, a button opens it in a tab, and `this` is the note.
- The wheel goes past the table of a block, unless the reader works in it.
- A view of a type that Focus does not know is shown as a table, and a line says so.
- Views of cards are drawn as cards, with their pictures or their color. A picture of a server is asked for only when the settings let every note do it.
