# `focus.view.assistant`

The panel that talks with a model about the notes. It follows the rule of `../README.md`; `focus.chat` does what takes time.

- `panel.blood`: what the panel holds, its messages, its wishes, and `update`. `hear.blood`: what it does with the news of `focus.chat`. `moves.blood`: the thread and the menus.
- `thread/`: what was said. A `Thread` has an `Exchange` for each question, with what the model thought, said, called and wants to change, in order. A `Said` is a text: a page of `focus.page` that is only read.
- `context.blood`: the note on screen, what is selected in it and the notes that were added, and how they are put before the question. `action.blood`: the actions, and what their answer offers.
- `composer.blood`: the box of the question, which is a page too, and the notes named after an `@`.
- `guide.blood`: where the model runs, in three steps. `words.blood`: failures, tokens and prices in words. `cite.blood`: the notes that an answer names become links.
- `rows.blood`, `layout.blood`: the thread cut in rows, and the texts laid out with the fonts of the window. `draw/`: the painting.

## For the window

- `Panel.new`, `follow` when the settings or the vault change, `see` when another note or another selection shows.
- Once per frame: `resize`, then `settle`, which takes in what was typed and gives wishes too. `panel` draws it, `over` its menus, last in the root.
- `Wish.Ask` goes to `Chat.ask`, whose number goes to `Panel.wait_for`. Every news of the chat goes to `Panel.hear`.
- `Wish.Names` is answered by `Panel.name`, `Wish.Read` by `Panel.give`.

## What is sent

A question goes with what the reader sees in the list over the box, and nothing else: the note on screen, what is selected in it, the notes that were added. Each can be taken out. After a stop or a failure, what the model said is not sent again. `focus.chat` hides the secrets. A restricted vault is only read.

## What differs from the Rust version

- The question is written in the same page as the notes: it wraps, it undoes, and it shows its Markdown.
- A question is answered in its own language, and an action in the language of the interface.
- The lines of a change are whole, and each word that differs is marked. They were cut at the width of the panel.
- A conversation that an action began is called by the action and its note, and not by the start of the prompt.
- Escape stops the answer. Up, in an empty box, brings the last question back.
- Tab never stays in the box. Shift and Tab go to the change that waits, or to the thread.
- A conversation is removed at once, and a message offers to bring it back.
- The list of the conversations is used with the arrows, Enter and Delete. `Tab` passes it in one step.
- The empty panel offers the actions that can be used on what is on screen.
- What the provider says about a failure is under the words of Focus.
- The guide keeps the key only once the provider accepted it.
- An answer with a change that failed says so on the change.
- The thread stays where the reader is while an answer grows, and follows it again from its end.
- What went wrong is told in the thread, with one button for what to do next.
