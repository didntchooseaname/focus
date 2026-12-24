# `focus.view.attachments`

The card that gives the attachments the names and the folders of the settings, and the one that finds those that nothing uses.

- `Panel.open(job, snapshot)` opens it: `.Tidy(scope)` for a note or the vault, or `.Orphans(trash)`.
- `Panel.update(msg, snapshot, m)` answers with what it wishes. `Plan` is `Porter.plan_tidy`, whose number goes to `Panel.asked` and whose answer to `Panel.hear`. `Act` is for the vault, and what comes of it goes to `Panel.acted`, which answers nothing for the acts of others.
- `Picture` asks for the picture of the file that the keyboard is on, at most `PICTURE_W` by `PICTURE_H` points: `Panel.take_picture` takes it. The picture before is not on the screen any more.
- `Panel.resize(window)` gives the size of the window, `over` draws the card, `Spot.id` tells where the keyboard goes.

Files go to the trash one after the other, so that the reader can stop, and each is looked up again before: one that a note uses by then stays. What is under way goes on when the card is closed, and is told in a message at the end.

A file that HTML in a note names, such as `<img src>`, or that a canvas shows, counts as used: `focus.core` decides it for the list, and once more before each file goes.

## What differs from the Rust version

- The changes stand in groups: the renames with the new name alone, the moves with the new path, and the duplicates with the file that is kept.
- What stayed is told with the reason, all of it. The Rust one showed six paths.
- A file that a note uses since the card is open does not go to the trash.
- A file that only HTML shows is used. The Rust version offered it to the trash.
- The size of what is chosen is told, and the trash can be stopped.
- The name of a file comes before its folder, so that a long path does not hide it.
- Space chooses the file that the keyboard is on, and Enter in the list throws nothing away. In the Rust one Enter did, wherever the keyboard was.
- There are no small pictures in the rows: the one of the file that the keyboard is on shows under the list.
