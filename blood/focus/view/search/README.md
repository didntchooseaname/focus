# `focus.view.search`

The search in every note: what has the words of the query, then what is close to it in meaning, and other words in place of those that were found. It follows the rule of `focus/view/README.md`.

## Using it

1. `Panel.resize(height, density)` and `widen(width)` with the room of the panel.
2. `panel` draws it. Its messages go to `update`, and each wish that comes back is granted.
3. `refresh()` when the vault changed, `vault_replaced()` when another one is open.
4. `follow(settings, density)` at the start and when the settings change: what a letter finds, how many notes are listed, and whether the assistant is offered.
5. `show(.Hidden)` when another panel takes its place and `show(.Shown)` when it is back. Nothing is looked for while the reader does not see it.
6. What `focus.meaning` says goes to the panel:

| News | Panel |
|---|---|
| `State(state)` | `hear_meaning(state, density)`, which may wish something |
| `Changed` | `refresh_meaning()`, which may wish something |
| `Found { number, found }` | `answer_meaning(number, found, snapshot, density)` |
| `NotFound { number, failure }` | `miss_meaning(number, failure, density)` |

| Wish | What the window does |
|---|---|
| `Ask` | `focus.find`, for `question()` with the pace `ThenAll`, then `wait_for(number)`; the answer goes to `answer`, what is found later to `answer_more`, and the nearest words, when there was nothing, to `hear_meant` |
| `AskAgain` | the same with the pace `Whole`: a list that shows is brought up to date once, and keeps its order |
| `Forget` | stops the search by words |
| `AskChanges` | `focus.find`, `ask_replacing` for what `replacing()` gives, then `wait_for_changes(number)`; the answer goes to `answer_changes` |
| `Act(act)` | does it, as the acts of the other panels, then `acted(act, outcome, messages)`, whose wishes are granted too |
| `Say(notice)` | a message at the foot of the window, with what undoes the act |
| `Attend(spot)` | gives the keyboard to `spot.id(panel)` |
| `AskMeaning` | `Meaning.ask(meaning_question(), MOST_NEAR)`, then `wait_for_meaning(number)` |
| `ForgetMeaning` | `Meaning.cancel()` |
| `Remedy(TryAgain)` | `Meaning.try_again()` |
| `Remedy(FetchModel)`, `Remedy(StopFetching)` | `Meaning.fetch_model()`, `Meaning.stop_fetching()` |
| `Remedy(Ask)` | asks the reader whether the text of the notes may go to the service |
| `Remedy(Stop)` | takes the yes of the reader back, for this vault and this service |
| `Remedy(Trust)` | shows the question about the trust in the vault |
| `Remedy(OpenSettings(page))` | shows the settings, at that page |
| `AskAssistant { words, query }` | asks the assistant beside the page about the words; `query` is the whole query when it has more than words, for its searches |
| `Open(opening)` | shows the note, at the line |

## What is close in meaning

- It is under what the words found, with a title that folds it. A note that the words found is not listed again.
- A query with an operator, an exclusion or a regular expression has no question by meaning: what is close would not follow it. The words between quotes are part of the question.
- While the index is made, what it has already is found, and the list grows with it.
- A note that is far under the best one is left out: a model gives a likeness to every note.
- With an online service, a line at the foot says that what is searched is sent to it, and names it. No question goes before the reader said yes, and each fault says that the search by words goes on.
- Its state is said under the list, and nothing is said when it is off or ready. When what is close is out of sight, one line leads to it, and so does Ctrl or Cmd with the arrow down.

## The assistant

One row, after all that was found or under the hint when nothing was, asks the assistant about the words of the query. It is there when `search.ai` and the AI are on and the query has a word; a regular expression has none.

Enter on that row asks, and so does Ctrl or Cmd with Shift and Enter from the field. Enter alone never does, even when the row is the only one: nothing leaves the machine because a search was typed.

## Other words in place of what was found

`show_replace()`, or Ctrl or Cmd with Shift and R, shows a second field and lists the lines that would change, each as it is and as it will be.

- What changes is what the search found: with its case, its whole words, its expression. A filter such as `tag:` or `path:` only chooses the notes. Words without quotes have to follow each other.
- `$1` and `${name}` are groups of a regular expression. Elsewhere they are what they say.
- A box leaves out a line or a whole note, and Ctrl or Cmd with D the row that is chosen. It stays out while the new words are typed and while the notes change, until another question is asked.
- Writing is one act of `focus.desk`, with one undo. A note that is not what was read is left as it is, and named.
- The changes are made on the texts of the disk, never on what the list shows.
- A property that is not text, the name of a property and the places of a canvas stay as they are, and the foot says how many did. A property gets quotes when its new words need them.
- A link that would lead elsewhere is told before anything is written.

## The ```query blocks of a note

`Queries` keeps what the blocks of one page find. The page gives a room to each: `Page.set_rooms`, with `focus.view.search.QUERY` among the names.

1. After `Page.settle`, call `follow(note, mut page, density, m)`. When it says `Changed`, settle the page again.
2. While `awaits()` is false for every page of the window, `ask(page, exact)` gives one question of a block near the window. Ask it of `focus.find` with an `Asking` of its own and the pace `Whole`, tell `wait_for(number)`, and give the answer to `answer`. Then ask again: one question at a time, since another one would stop the first. Call `ask_again()` when the question was stopped and its answer will not come.
3. `vault_changed()` when `focus.find` says `Ready` or `CaughtUp`.
4. Paint the page with `focus.page.housing_page`. In its closure, `has(room)` tells the rooms of these blocks: draw `query_block` in a `View.scope` with the key `QUERY`.
5. `update(mut page, msg)` does what the reader did: `Open(opening)` shows a note, `LookFor(text)` shows the panel of the search and gives it that text with `look_for`, `ShowCode` gives the keyboard to the page.

A block lists the 20 best notes with 5 lines of each. The note that holds the block is not one of them: it always has the words of its own query.

## Files

- `panel.blood`: the state, the messages, the wishes.
- `near.blood`: what is close in meaning, and what is known of the task that looks for it.
- `swap.blood`: what would change, and what the reader leaves out.
- `queries.blood`: what the blocks of a note find.
- `view.blood`, `near_view.blood`, `swap_view.blood`, `queries_view.blood`: the drawing.

## The room of a line

A row shows as much of a line as it has room for, with `…` where the rest is left out. What fits is known before anything is drawn, from the letters of Inter (`focus.view.list.room_of`) and 3 % more, since a word that was found is bolder. The bar of the scroll and the edge of the panel have their place beside the rows.

The tests of the layout draw without fonts, where every letter is 7.8 points wide, more than most are in Inter: what a line of a note takes there is not judged.

## What differs from the Rust version

- A folder is cut before the name of its note, and left out where only an ellipsis would show.
- Nothing found is said once. What to do about the case and the whole words is said only when one of them is asked for.
- What the words find and what is close in meaning are in one list, told apart. There is no switch from one to the other.
- Each close note shows the passage that says it, in two lines, and opens at its line.
- A model that is missing is said, with a button that has Ollama fetch it and the command to type for it.
- A search that finds nothing while the search by meaning is off says that there is one.
- Replacing is a second field over the same list, and no other window. What goes and what comes are on two lines, each with its marks.
- A search that ran out of time says so, with `+` after its counts, and reads the rest of the vault once the typing rests. What it finds then comes after what is listed, and the counts become those of the whole vault. The Rust version gives what it had read by then as the count of the whole vault.
- When the vault changes, the notes that are listed keep their places. Only a new question sorts them again.
- A line that is longer than its row starts near the word that was found, or that changes, so that it shows in a panel of any width. What goes and what comes start at the same word.
- A line can be left out, and not only a note.
- A replacement is undone at once with one press, and one that was cut short is offered again at the next opening.
- What changes is what the search found, accents included. The replacement had a pattern of its own, which left out `café` when the search found it with `cafe`.
- Words in a row are found over the end of a line too, and a regular expression may match several lines.
- The properties of a note stay readable whatever the new words are, and so does a canvas.
- There is no assisted search of its own. What a question is about is found by its meaning, and nothing of it leaves the machine unless the reader chose an online service. The assistant beside the page searches with the same queries, reads the notes it finds and names them in its answer: a row of the list asks it.
- A block with a query is a list that the keyboard goes through, with the marks of what was found, and its notes fold. When the vault changes, the notes that are listed keep their places.
- A button of the block shows its query in the panel of the search, with all that it finds. So does the row that counts the notes that are left.
- A query that only has an operator that is not known is looked for as text, as in the panel, and an empty block says what to type.
