# focus.syncing

Keeps a vault in step with its repository for a window, which asks and never waits. `focus.sync` does the
synchronization; this package says when, with which token, and what the reader has to know.

```blood
let s = Syncer.new()?
fork { s.serve() }                                       // until s.close()
s.open(Opening.new(root, reader, settings, versions))    // a vault, and what its settings ask for
s.rest()                                                 // no vault is open any more
s.changed()                                              // each time the vault changes
for news in s.news() { .. }                              // when s.descriptor() can be read
```

- `syncer.blood`: `Syncer`, what it is asked and what it tells.
- `agenda.blood`: when the next one is due. `target.blood`: what the settings mean for `focus.sync`.
- `work.blood`: the task.

`News.Due` comes before each synchronization: save the notes, then call `ready`. Without an answer it goes on
after ten seconds, and loses nothing: what is typed and not saved meets the server's version later.

## What it promises

- What a synchronization replaces goes among the versions of the note, also when it fails afterwards.
- Deletions that are too many wait for the reader. Until the answer nothing is synchronized by itself.
- The token goes to the server of the settings only. It is kept in memory and asked of the keyring again when
  the reader wants a synchronization, when the server changes or when the server refuses it.
- `close` ends the waits for the server. A last synchronization then sends what was changed, for ten seconds
  at most, and only when the settings want one.

## What differs from the Rust version

- A change made within three seconds after a synchronization is sent like the others. It waited for the next
  change or for the regular one.
- When git was busy or a note changed in the middle, the next try comes within a minute, also when the
  settings do not synchronize after a change.
- The versions that were replaced are kept when the synchronization fails after its merge.
- A decision about deletions holds until a synchronization did it: a server that cannot be reached does not
  bring the question back.
- The keyring is not asked at each synchronization, so a locked one has one question for the reader and not
  one each five minutes.

## Tests

They drive the real git between two folders and a repository on the disk, without a network or a keyring.
