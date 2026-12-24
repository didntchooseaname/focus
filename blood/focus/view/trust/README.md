# focus.view.trust

The question about a vault that may come from someone else: what it has that can reach the rest of the machine,
and whether the assistant and the agents may write in it.

    focus.view.trust.question(mut v, t, m, "trust", survey, .Trust(.Yes), .Trust(.No))
    cmds.focus(focus.view.trust.keep_id(at))

It has no state. The window keeps the `focus.core.Survey` that `Clerk.look_over` brings, asks when
`survey.is_notable()` and the vault is not in `settings.vaults.trusted`, and draws the question last in its root.
Until the answer is yes, the vault is restricted.

- Give the keyboard to `keep_id`: Enter then changes nothing. Escape and a press beside the question do the same.
- `News.Survey` says its root: an answer for a vault that was left is for nobody.

## What differs from the Rust version

- A name that comes with the vault is shown on one line, in the order in which it is written, and is cut when it
  is long. A line break or a character that turns the text around could make it pass for a part of the question.
- Eight plugins are named and the others counted. All of them were, however many.
- When there were too many files to look at all of them (200,000), the question says so. Such a vault is not trusted before the reader says it: what was not looked at is not known to be harmless.
- A screen reader is told that it is a dialog.

## Tests

In a window of the test, in the four languages, both themes and two sizes.
