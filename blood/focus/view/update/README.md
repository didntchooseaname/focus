# focus.view.update

The banner of a new version of Focus: what is out, how the download goes, and the restart. `focus.updating`
does the work.

```blood
for news in updater.news() { for wish in p.hear(news, m) { .. } }
for wish in p.update(msg, m) { .. }
banner(mut v, t, m, "update", p)           // over the notes; draws nothing when there is nothing to say
```

- `panel.blood`: `Panel`, `Msg`, `Wish` and what one makes of the other.
- `view.blood`: the banner, and its height for who shares the room with it (`Panel.height`).

`Wish.Skip` is for `General.update_skipped`; the owner then calls `Updater.follow` again.

## What differs from the Rust version

- A version that is put away says so in a message with "Undo". It was hidden for good without a word.
- Where Focus cannot install a version, or could not write it, the button says that it opens the download
  page. It said "Download" and "Try again".
- Where Nix brought Focus, the banner says that its configuration brings the new version too, and its button shows what is new.
- A download has a bar beside its numbers.
- A failure is written on as many as three lines. It was cut at the end of the first.
- The button that goes on keeps the keyboard from one step to the next: Enter installs, then Enter restarts.
- A version that did not start is told of, and is not offered again by itself.
