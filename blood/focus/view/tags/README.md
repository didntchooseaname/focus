# `focus.view.tags`

The tags of the vault as a tree: looking for their notes, and giving them other names. It follows the rule of `focus/view/README.md`.

## Using it

1. `Panel.resize(height, density)`, then `list_tags(snapshot)` whenever `is_stale()` says so. `vault_changed()` makes it stale.
2. `panel` draws it in its place, and `over` draws its menu, last in the root of the window.
3. Grant each `Wish`:

| Wish | What the window does |
|---|---|
| `Search(tag)` | looks for the notes that have the tag, or one under it |
| `Preview { from, to }` | `focus.linking.Linking.renaming`, whose number goes to `wait_for_notes` and whose answer goes to `previewed` |
| `Act(act)` | `Order.Act`; a `RenameTag`, whose outcome goes to `acted` |
| `Copy(text)` | the clipboard |
| `Say(notice)` | a message at the foot of the window; its `undo` is an act |
| `Attend(spot)` | the keyboard, at `Spot.id` |

`unfolded` and `unfold` keep the open folds from one start to the next.

## Files

- `tree.blood`: the order of the tags, and which of them show.
- `panel.blood`: the state, the messages, the wishes, the keyboard.
- `naming.blood`: another name for a tag.
- `touched.blood`: the notes that this name would change.
- `view.blood`: the drawing.

## What differs from the Rust version

- A field looks for a tag, and so does what is typed on the rows. What the tags found are under stays in sight.
- The tags can be in the order of how many notes have them.
- A new name is written in the row of the tag, with F2, and not in a window. What comes of it is said under the rows while it is written: how many notes change, or that the two tags become one.
- The notes that change are listed there before Enter, those that cannot follow first with the reason. Up and Down go through them from the field.
- A new name can be undone from the message that says it is done, even when two tags became one: every note gets the text back that it had.
- The keyboard follows the tag to its new name, and a filter that would hide it is emptied.
- Left, Right and Space open and shut a fold.
- Ctrl C copies the tag.
- In Arabic, the sign of a tag stands at its left when the tag is in Latin letters, and at its right when it is in Arabic ones.
- A tag such as `red-x`, between `red` and `red/ad`, no longer hides the fold of `red`.
- The rows are one stop of Tab.
