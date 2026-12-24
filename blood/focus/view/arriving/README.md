# focus.view.arriving

The question before an address writes in a note, and the words for all that comes from outside the window.

    let q = Question.of(plan, window)
    v.scope("arriving", { move msg => .Arriving(move msg) }) { mut v => question(mut v, t, m, "asked", q) }
    cmds.focus(leave_id(over.child("arriving"), "asked"))
    if q.update(move msg) is .Some(answer) { .. }

- `Question.of` compares the texts once. The window keeps the question until `update` has an answer: on `.Write`, it
  gives `q.plan.order()` to the desk. `resize` folds the lines again when the window changes.
- Give the keyboard to `leave_id`: Enter then writes nothing. Escape and a press beside the question do the same.
- `refusal_words`, `outcome_words`, `route_words` and `capture_words` say what was refused, how the writing ended,
  what was not opened of the files that were given, and why a line was not added.
- `run_capture` is all of `focus capture`: it speaks the language of the settings and answers the exit code.

## What the question shows

- The whole path, whether the note is new, and the lines that come and go, with two lines around them.
- A line that is long is cut after 400 characters, a text after 300 lines, and what is not drawn is counted.
  A character that does not show leaves a mark: a text cannot look like another one.
- The properties that the note keeps although the text has other values.
- The lines scroll alone, so the path stays in sight. They are one stop of Tab, and the arrows go through them: all
  that is to be written can be read without a mouse. A line that is wider than the card is folded.

Two texts that are too large to compare are shown one after the other: what goes, then what comes.

## What differs from the Rust version

- The question shows where the text goes, as a change. It showed the text alone.
- The keyboard is on the button that writes nothing. It was on the other one: a page could open the question as the
  reader pressed Enter.
- Characters that do not show leave a mark, and what is too long to be drawn is counted.
- What is not opened, and why a line of a terminal was not added, is told in the language of the settings.

## Tests

In a window of the test, in the four languages, both themes and two sizes.
