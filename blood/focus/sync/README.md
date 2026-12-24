# focus.sync

Keeps the notes of several devices in one git repository, on GitHub, Forgejo, Gitea or any server that
git reaches. It drives the program `git`, 2.25 or later; 2.38 or later predicts a merge before doing it.

- `engine.blood`: `sync(root, remote, options, stop)`, one synchronization, and its `Report`. A failure
  is a `Failure`, with the report of what was done before it.
- `inspect.blood`: `inspect`, `pending_changes`, `probe`, `restore`, `blob`.
- `forge.blood`, `api.blood`: the addresses of a service, and `Account` with `check` and `create`. An
  `Account` exists only for a server and a token that can be sent.
- `names.blood`: `copy_name`, the name of a second copy, and `device_name`.
- `merge.blood`: one function, `decide`, says what becomes of a file changed on both sides.
- `attempt.blood`: a merge is announced in `.git/focus-merge` before git writes a file, so that one cut
  in the middle is undone and started again.
- `ignored.blood`, `guard.blood`: a file that git ignores, and many deletions at once.
- `git.blood`, `listing.blood`, `command.blood`, `files.blood`: the program and what it answers.

## What it promises

A synchronization can fail or be stopped at any point without losing a text:

1. What is on the disk is committed before anything is merged.
2. A note changed on both sides keeps this device's version, and the other goes to a second copy
   beside it. A change wins over a deletion.
3. A version that is replaced on the disk is named in `Report.replaced`, with its content.
4. More than ten deletions at once wait for the reader, in both directions.
5. A merge that fails is undone, and one that a crash left is undone or finished by the next
   synchronization, whichever keeps every text.
6. Nothing is ever sent by force.

## How it is proved

- `protocol_tests.blood` is a model of the protocol, checked whole with `verify`: two devices type,
  delete, rename, synchronize and stop at any step. In every state no word is lost, and the devices
  always end up equal. Seven protocols with one mistake each are found wrong, so the model sees them.
- `crash_tests.blood` stops the real git at each command of a synchronization, and kills it while it
  writes a file. `walk_tests.blood` does anything at random on two devices. Both look for every word
  typed. `--seeds=16` tries every step of the first; more seeds are more walks for the second.

One gap is left, of a few milliseconds: a file saved between the moment git compares it with its index
and the moment git writes it is replaced by git. The next synchronization cannot know it.

## What is on the server

An ordinary repository: one branch, the notes as they are, and a last line `Focus-Device: NAME` in each
message. There is no manifest and nothing is encrypted. A vault synchronized by any version of Focus,
or by git alone, goes on with this one.

## What it does and git alone does not

- A file that this device leaves out (`Options.leave_out`, `.gitignore`) and that the server also has
  would be written over by a merge without a word. Its content is saved first and is in the report.
- A name stands for itself: `note[1].md` is not a pattern that also restores `note1.md`.
- `restore` leaves a file that was written again since.
- Names that are not UTF-8 go through, and a second copy never has a name too long for the disk.
- About half the commands of the first version are run, and few when there is nothing to do.

The library `pkg/git` is not used: it does not know the ignore rules and the filters of the reader's own
configuration, and it cannot reach a server.

## Trust

Git and `curl` do the network, with their own TLS. What is no token (it has a space or a letter
outside ASCII) goes to no server: `NotAToken`. The token goes to the server of the settings only:
in the environment of git and on the standard input of `curl`, never on a command line. No
cryptography of Blood is used here.

## Not tested here

A synchronization through a real service needs an account and a network. The tests use a repository in a
folder, and a server on the loopback for the questions to a service.
