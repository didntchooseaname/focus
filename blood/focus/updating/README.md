# focus.updating

Looks for new versions of Focus for a window, which asks and never waits. `focus.update` finds and checks a
release; this package says when, and tells the window. Nothing is installed without `Updater.install`.

```blood
let u = Updater.new(focus.update.Source.official(), running)?
fork { u.serve() }                                       // until u.close()
u.follow(Habits { looks: g.update_check, skipped: g.update_skipped })
for news in u.news() { .. }                              // when u.descriptor() can be read
u.started()                                              // once the window shows
```

- `updater.blood`: `Updater`, what it is asked and what it tells. `work.blood`: the task.
- `restart.blood`: `restart`, for the end of `main` once the reader wants the new version, and `resume`, for its start.

With `Habits.looks`, the server is asked ten seconds after the start, then an hour after each answer. A
question that nobody asked tells of a new version and of nothing else: neither a failure nor "up to date".
Once a version is installed, nothing more is asked before the next start.

`close` ends a download. What is installed is replaced whole or not at all, as `focus.update` promises.

After an update of a folder, the version before stays beside it until `started`. When the new one stops before that,
its next start puts the version before back and becomes it (`resume`), and that one tells of it (`News.PutBack`).

## What differs from the Rust version

- The new version takes the place of the one that runs, with its number, instead of being started beside it:
  what waits for the end of Focus, such as a terminal, goes on waiting. Windows has no such call, and
  `restart` fails there.
- How Focus was installed is found once, at the start, and not at each question.
- A stop that comes before the download starts is obeyed.
- A new version that does not get to its window gives its place back. It stayed, and Focus did not start any more.

## Tests

The server and its signed releases are written in the tests: no network, and no key of Focus.
