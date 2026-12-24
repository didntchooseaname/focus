# focus.view.sync

What the reader sees of the synchronization: a line in the status bar, and a card above it that the line
opens. `focus.syncing` does the work.

```blood
for news in syncer.news() { for wish in p.hear(news, m) { .. } }    // what the task tells
for wish in p.update(msg) { .. }                                    // what the reader does
line(mut v, t, m, "sync", p)                                        // in the status bar
over(mut v, t, m, p, lift)                                          // last in the root, above the bar
```

- `panel.blood`: `Panel`, `Msg`, `Wish` and what one makes of the other. Nothing is done here: the owner
  grants the wishes.
- `words.blood`: what each trouble says, and the question about deletions.
- `view.blood`: the line and the card.

The line is for a vault that is synchronized: the owner leaves it out of the others.

## What differs from the Rust version

- The line always does the same thing: it opens the card. A press used to synchronize, to open a note, to open
  the settings or to ask a question, depending on what the line said.
- The card shows the whole of an error, which a tooltip cut, with the settings one press away.
- All the notes with a second copy are listed, each with a button that compares it, and not only the first one.
- A question about deletions names every file in a list that scrolls. It named three.
- The question stays on the card, and "Later" is a press on Escape: the line keeps it. It was a message at the
  foot of the window that stayed over what is under it until the answer.
- A failure that the settings repair, such as a token that is refused, has a button to them in its message.
- All of it is reached with Tab, Enter and Escape, and the keyboard goes back to the line.
