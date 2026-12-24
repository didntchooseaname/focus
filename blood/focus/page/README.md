# focus.page

A note, read and written on the same page. The words stay where they are when the caret comes: only the
paragraph, the cell or the block where it stands shows its marks.

- `page.blood`: `Page` holds a note and what is laid out of it. The window gives it events with `take`,
  calls `settle` once per frame, then `page` paints. What it cannot do itself, such as following a link,
  comes out of `errands`. A page can be written in as soon as it is made, before `resize` gives it room.
- `heard.blood`: the page as a screen reader hears it (`focus.heard`): what each block is, its words, where they
  are, where the caret is, and a press. The paragraph that is open is heard with its marks, as it shows.
- `hand.blood`, `moves.blood`: the pointer and the caret. `geometry.blood`: from a point to a byte, and back.
  `seen.blood`: the place beside another one as it is seen, in a line read both ways.
- `composing.blood`: what an input method composes. It is laid out where it will be written, and `Page.text`,
  `Page.version` and `Page.selection` tell the note without it.
- `lay/`: from the text to runs of text and shapes, each with its place in the source.
  - `fields.blood`: where the caret can stand. A note is a list of fields: a paragraph, a cell, the lines of
    a code, its language. What holds them together is in none: the bullets, the pipes, the fences.
  - `blocks.blood`, `table.blood`, `head.blood`: one function for each kind of block. They write to a
    `Press`, which gives a `Sheet`.
  - `start.blood`: the side a block starts from. `press.blood` has the columns, which know theirs: a list, a
    quote or a table is laid out once, for both sides.
  - `type.blood`: the size, the fonts and the colors of the words, as `Typesetting` says them. `Typesetting.fonts` has the
    font of the words and that of the code; `set_type` lays the note out again when one of them is another.
  - `ruler.blood`: how wide words are. `Ruler` is a service, so that the tests need no window and no font.
  - `story.blood`, `source.blood`: a paragraph as it reads, and as it is written. `code.blood`: its colors.
  - `pictures.blood`: the room of a picture in a line, and the words in its place while it does not show.
  - `written.blood`: a part as its file has it, for the source mode.
  - `formulas.blood`, `drawings.blood`: the same for them. `shelf.blood` keeps each once, whatever the number of
    places that say it.
- `pictures.blood`: which pictures the page wants, what it is told of them, and what the reader does with them.
  `formulas.blood`, `drawings.blood`: which ones have to be laid out. `values.blood`: what shows in the place of
  some words of code, which `lay/filling.blood` puts among them.
- `follow.blood`: what the caret is in opens from the keys (`open_at_caret`): a link, an embed, a tag, a footnote.
- `reading.blood`: the caret and the keys of a note that is only read.
- `aside.blood`: the lines of the source that are not cut. `numbers.blood`: the numbers of the lines beside the source. `kept.blood`: what the reader looks at stays where it
  is when the note is laid out in another way.
- `guests.blood`, `lay/guests.blood`: the notes that show inside this one.
- `rooms.blood`: what the owner draws in the place of some code, such as a table. `lay/rooms.blood` keeps its place.
- `above.blood`: the room above the text, where the owner shows the properties. The caret, what is selected and what is
  found stay out of them, and what the owner changes there is undone with the rest.
- `write/`: what changes the text.
  - `draft.blood`: the text, what is selected, and what can be undone.
  - `edits.blood`, `habits.blood`, `indent.blood`, `numbers.blood`: what is typed, and what Enter, Tab and
    Backspace do in lists, quotes and code. `pairs.blood`: brackets and marks that close by themselves.
  - `fences.blood`: into a code, a formula or the properties, and out of them. `remains.blood`: what a cut
    leaves of the blocks it takes a part of. `paste.blood`: a text takes the form of the place it goes to.
  - `element.blood`: what the caret is in, and what can be done with it. `grid.blood`: a table as text.
  - `shapes.blood`, `signs.blood`, `carry.blood`: headings and lists, marks around words, blocks that move.
    `habits`, `numbers`, `paste` and `grid` only know text.
  - `ground.blood`: what the caret is in, for the suggestions. `clip.blood`: the clipboard.
  - `chosen.blood`: where the first and the last line that are selected are in the window. `looks.blood`: the kind of
    block and the marks that they have, and `turn_into`, which makes another kind of block of them.
  - `seek.blood`: the words that are looked for, and what is put in their place.
- `lift/`: a block, an item of a list or a row of a table is carried by the handle beside it.
  - `outline.blood`: what can be carried, as whole lines. `rearrange.blood`: the note once some of it is
    elsewhere, with the marks, the numbers and the empty lines that fit there. It only knows text, and the
    keys that move a block use it too.
  - `grip.blood`: the handle. `gaps.blood`: the places where something can land, measured once in the note
    without what is carried, so that what shows at one place never moves the others.
  - `lift.blood`: what is in hand. `pull.blood`: the text that comes to the pointer at an edge: the owner
    calls `pull` for each frame while `is_pulling`.

Only the parts that show are laid out. An edit reads again and lays out again the parts it changed, not
the note. A test writes at random in random notes and compares the page with that of the same note opened
again: it must be the same to the point. Another one (`write/elements_tests.blood`) puts the caret at every
place of every kind of element, strikes the same keys, and cuts between any two places: what is before and
after must stay what it was, and one undo must bring everything back.

## The source

`Mode.Source` shows the note as its file has it, in the letters of code: every byte is there, the marks are fainter than
the words, and code has its colors. There are no pictures, no formulas and no handles.

- Each part has one field, from its first byte to its last, and the line break between two parts belongs to the first.
  The arrows, a selection and a cut go through all of it as in a plain editor.
- What is typed, Enter, Tab, the pairs and the commands do what they do in the page. What is pasted stays as it is.
- `set_mode` keeps what is read and the caret where they were on the screen.
- `Aids.numbers` puts the number of each line beside it. A line that is cut by the width has one.
- `Aids.wraps` set to `Off` leaves the lines as long as they are. The text comes from the side with the caret, the wheel
  (Shift and the wheel of a mouse) and a selection that goes past the edge. A line of more than 7,000 letters is still
  cut, since all of a line is painted when some of it shows.
- Ctrl and a press open a link, since a press alone puts the caret.

## The caret of a note that is only read

`Mode.Read` has no caret, and the arrows scroll. Left, Right, or Shift with any arrow brings one (`reading.blood`), where the
note was pressed last, or on the first line of the window when that is out of it: the text does not move for it. The arrows
move it then, Shift selects, Ctrl+C copies, Enter follows the link where it is, and Escape takes it away. No block opens for
it and nothing is written. `set_mode` keeps it when the note is to be written in.

## What is selected

`chosen` is for a bar over what is selected (`focus.view.marking`). It is None while nothing is selected, while the pointer
still selects, while something is carried or composed, and in a note that is only read, so that a page without a selection
costs nothing. An end that is out of the window is None too. `put_at` says where the page is in the window: the owner knows it
before an event does.

`looks` says the kind of the first block that is selected, and the marks that all of the words have. A selection of more than
64 KiB says no mark. `turn_into` changes whole blocks, and the items of a list one by one:

- A heading, a paragraph and an item give their marks for those of the new kind, line by line. An item keeps its depth from one
  kind of list to another, and the numbers go on from one block to the next.
- A quote and a callout take all that is selected as one, with the lists and the titles that are in it. What was a quote, a
  callout or a code loses its marks first; the title of a callout becomes a line.
- A code gets a fence that is longer than any in it.
- A table, a formula and the properties have no kind and stay as they are.

## Pictures

The page reads no file. `pictures` says which ones it wants, by the name that the note gives them, and in which box
once their size is known; `tell_picture` gives it their size, their textures, or the words that say why they do not
show. `focus.view.album` does this for all the pages of a window.

- The room of a picture is held as soon as its size is known. What shows stays where it is when a picture above it
  takes its room, and so does the caret.
- A picture is an element, as a table is. A press takes it: it is what is selected, so it is copied, cut, replaced
  or carried as any selection, and its paragraph stays closed. A second press or Enter opens it, by the errand
  `Follow` with the form `Embed`. An arrow goes beside it and shows its source.
- Its edge sets its width, written as Obsidian does: `|300`. Near its own width the number goes away, and Escape
  leaves all as it was. `picture_here` and `size_picture` are for a menu.
- The caret in its paragraph shows the source, and the picture under it.
- A press on a picture that is held asks for it: `pictures_asked` says so.

## Formulas

A formula stands on the line of the words around it, or in the middle of the column when it has lines for itself.
`formulas_wait` says that some are to be laid out, and `lay_formulas` does it with the font of the owner, who also
gives the words for a mistake. `focus.view.album` does this too.

- The caret in a formula shows what writes it. What it gives shows at the same time: under it on the page when it
  has lines for itself, or on a card under the words when it is among them, so that nothing moves as it is typed.
  When it is wrong, the same place says why.
- One that is wider than its column is made smaller. One that is wrong shows what writes it, behind a sign.
- Each is laid out once for all the places that say it. Those far from the window keep their size and give back
  their letters, beyond 128 of them.

## Drawings

The code named `mermaid` shows what it draws. `drawings_wait` and `lay_drawings` do as those of the formulas, with
the look of the owner: a drawing has its colors in it. `focus.view.album` does this too.

- A press on a drawing opens its code, with the drawing under it, which follows what is typed. While the code is
  wrong for a moment, the last drawing that was right stays there, and a line says what is wrong and where.
- Its links open: an address in the browser, a note in the page.
- One that is wrong, or of a kind that is not drawn, shows its code and says why.
- A screen reader hears a drawing as a picture named with all its words, then its links, and hears what is wrong in a
  drawing or a formula after its code.
- A letter draws again the drawing that it is in and no other, whatever their number in the note.

## Notes in the note

`![[Note]]`, `![[Note#Part]]` and `![[Note#^block]]` alone in a paragraph show the note, or that part of it, under its name.
`has_guests` says whether there is any, `guests_wanted` which ones the page waits for, near the window first, and `tell_guest`
gives their text with its path, or the words that say why there is none. Told again, a guest shows its new text; the one of
before shows until then. `calls_guest` says whether a guest is still named. `focus.view.album` does this for all the pages.

- A name is read from the note that has it: `GuestCalled.note` is the path of the guest that names another one, and nothing
  for the note of the page. `pictures` and `tell_picture` take the same path, and a link in a guest comes as `FollowIn`.

- It is laid out as the page is, with its pictures, its formulas and its drawings. Its links open, its code is copied,
  and what folds in it folds.
- No caret goes in it: a press on its words shows what calls it, with the note under it. A press on its name opens it.
- Notes show each other three deep at most, and none shows in itself. A paragraph lays out 128 KiB of guests at most, where a
  guest counts 512 bytes and each of its blocks 64 more than its text: what is beyond is cut, and a line says so. A note of
  more than 1 MiB does not show, and a page holds 16 MiB of them. The text of a guest that is no more named is given back.
- A task in a guest is not turned and a footnote in it leads nowhere: both belong to the other note.

## Values in code

`tell_values` takes what shows in the place of some words of code, such as the address in the place of `$DC`: where
the words are in the note, what shows, and what the button of the code copies. The note stays as it is written, and so
does what is selected, cut or found in it.

- The code where the caret is shows as it is written. The others show the values on a chip, or a line under the words
  that have none.
- A list is for one version of the note: tell it again when `version` is another one. Until then the page moves the
  values along with the text, forgets those that were typed over, and carries them with their block.
- Only the parts whose values are others are laid out again.
- A secret comes as dots with its look. The page keeps what the button copies in memory only, and asks its owner to
  copy it, by the errand `Secret`.

## Rooms

`set_rooms(["base", ".base"])` gives a room to each code with the name `base`, and to each file that ends with
`.base` where it is embedded. `rooms` says which ones there are, with the name that made them, their text and
their width; `tell_room` gives one its height; `housing_page` paints the page and has the owner draw what is in them,
with its own buttons, fields and keys. `focus.view.bases.Blocks` does this for the tables of notes.

- A room keeps its number while its code is written, moved or carried, so that what is drawn there keeps its state.
- Where the caret is, the code shows, and the room is under it: what is typed shows at once. `open_room` puts the caret
  there.
- `rewrite_room` writes other lines in the code, as one change of the note that can be undone. They take the marks of
  the quote or the list that they are in. It does nothing when the code does not say any more what the owner saw.
- What the room does not take of the pointer is for the page: the wheel scrolls it.

## Right to left

A block starts from the side of its first letter, whatever the blocks around it do. Code, formulas and marks
do not count, and a block without a letter does as the one above it. `Typesetting.dir` says how a note is read
as long as it has no letter: the owner gives the direction of the interface. Code is read from the left, and
each of its words stays in its place.

In a line that is read both ways, a place between two bytes can be seen at two places. `Hand.side` says which
one: the caret stands beside the words that the pointer or the key came to. Left, Right and Ctrl with them go
as the line is seen; Home and End go to where its reading starts and stops. What is selected in it can be
several rectangles. `sides_tests.blood` walks such lines from end to end, and presses on each of their places.

A line without a letter read from the right pays for none of this but a look at its bytes.

`../../tools/reader` opens a window with a page. Its `check.sh` writes in it with a real keyboard and a
real pointer, on a screen that nobody sees.

While something is carried, the page shows the note as it would be, and `text`, `version` and `selection`
say the note as it is. The drop is one change; Escape puts everything back.

## The keys

Tab and Shift+Tab move an item or a line to the side, and go through the cells of a table. To leave the page with the
keyboard, press Escape and then Tab: Escape keeps the caret, drops what is selected, and leaves the next Tab to the
window. Any other key, a letter or a press takes that back. Shift+Insert pastes and Ctrl+Insert copies, as Ctrl+V and
Ctrl+C do.

## A page in a form

`focus.view.settings` writes its long texts in small pages. With `Aids.indents` off, Tab goes to the next control
in place of moving a line to the side. `is_on_first_line` and `is_on_last_line` say where an arrow would go out of
the text. The wheel over a page that shows whole is for what is around it.

## What differs from the Rust version

- One page in place of the reading view, the live view and the source view, which laid out the same note
  in three ways.
- The marks that hold a block together cannot be broken from the page. The caret goes over the fences, the
  bullets and the pipes; a cut across blocks leaves them whole. The command "Open block source" shows a
  block as it is written, marks included, until the caret leaves it.
- Backspace at the start of a code, a formula or the properties turns it into words, or takes it away when
  it is empty. Its last fence typed on its last line goes out of it. A fence typed or pasted in a code
  makes those of the code longer.
- Tables are written cell by cell where they are. Enter goes to the cell under, Tab to the next one, and
  both add a row at the end. Rows and columns are added, taken away, moved and set to a side from the menu,
  and a table whose columns are lined up in the text stays so. One without outer pipes gets them when a cell
  at its edge becomes empty, or the line would lose the cell.
- A callout changes its kind where it is, and a quote becomes a callout.
- The marks around words apply to every paragraph and every cell that is selected.
- A paste asks the window for what the clipboard has beside its text (`Errand.Paste`, `hold`, `land`): a page of a
  browser comes with its links, its lists and its tables. In code, in a formula and in a property the text goes in at once.
- What is pasted takes the form of the place: items in a list, one line in a cell, plain lines in a code.
- What the caret is in opens from the keys, in this place or beside it, and a footnote leads to its text and back.
- A note that is only read is read with the keys too: a caret comes with Left, Right or Shift, goes over the words, selects
  and follows links. The number of a footnote leads back to what calls it.
- A note that is embedded shows its pictures, its formulas and its drawings, and folds.
- The kind of a block that is given to several paragraphs makes one quote or one callout of them, and not one for each.
  Numbers go on from one to the next, and an item stays under the one it is in.
- An empty line between two blocks is a place for the caret only once it is there.
- The source is a mode of the same page, with the same keys, the same search and the same undo. The page stays where it
  is when the mode changes.
- The caret does not blink, so that an idle window draws nothing. This is what the fields of Blood do.
- A heading or a list is for all the lines that are selected, and takes the place of the marks they have.
- A block that moves keeps the numbers of a list in order, and never joins the block beside it.
- The handle has a column of its own, which no line of a list or of a quote crosses, and it stays when
  something is selected: all that is selected goes with it. What is carried shows, fainter, where it would
  land. To the right or to the left, an item goes in the one above it or out of it. A press on the handle
  selects its block, and one with Shift all of them up to it.
- Code has its colors while it is written too, also in a quote, and the properties of the note have them.
- Words are looked for in any case and with any accent, unless they have a capital or an accent. When they
  are replaced, those with other accents stay. All of them are replaced as one change.
- The search works in a note that is only read.
- A block in Arabic or in Hebrew starts from the right, with its bullet, its box, its bar, its columns and its
  handle. The arrows go to the side they show, in lines that mix both ways too.
- Chinese and Japanese are cut between two letters where the line is full, and not before a closing mark. The
  whole sentence went to the next line.
- Several pictures in one paragraph stand beside each other while there is room, as in Obsidian. Each had a line.
- A picture in a line, in a list, in a quote or in a cell shows there, at the width that the note says.
- The width of a picture is set by its edge, in cells too, and the menu can give it one or take it away.
- The page does not move when a picture appears above what is read.
- What is missing, refused or held for a press each has its look and its words, in the place of the picture.
- Formulas are set as in a book, in lines, titles and cells too. They showed what writes them. What one that is
  being written gives shows under it, or what is wrong in it in words.
- Down and Up in a cell go through its lines before they leave it.
- The caret cannot part the two signs that say a pipe in a cell.
- A drawing is sharp at any size, and stays while its code is written. The code alone showed then.
- A note opens with the caret on the first line under its properties, and not in them. An empty one says there how to
  begin, until the first letter.
- A table that is too wide cuts the longest words, and the short ones of the other columns stay whole. All the columns
  were made narrower alike, and each of them cut its words.
- What an input method composes is in its line, as large as the words around it, and moves them aside. A press or a key
  elsewhere gives it up. The note, what is saved and what is undone have only what was chosen.
- Files that the pointer holds near the top or the bottom of the page have the text come, as a block does.
- The caret has the same width everywhere: whole pixels, at any scale of the screen.
- What is selected from a paragraph through a whole code, formula or table takes its fences or its pipes with it. A
  fence alone was left, and the rest of the note became code.

## Still to come

