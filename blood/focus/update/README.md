# focus.update

Finds the latest release of Focus, checks who made it, and puts it in the place of the programs
that run.

```blood
let source = Source.official()
let installation = Installation.detect()       // nothing for a program that a distribution or a build put there
let release = check(source, running, stop)?    // nothing when no later version is out
install(release, installation, stop) { step => show(step.received, step.total) }?

installation.begin(running, process)           // first, before a window: `PutBack` says to start the version before
installation.started(running)                  // the window shows
installation.look_back(running)                // the version that did not start, once
```

- `release.blood`: `Source`, `Release`, `Progress`, and `Error` with `Error.message`.
- `signature.blood`: `ReleaseKey`, the public key of the releases and the signatures of `minisign`.
- `listing.blood`: the list `SHA256SUMS.txt` of a release.
- `download.blood`: `Download`, a file that comes from the server through `focus.http`.
- `installation.blood`: `Installation`, an image or a tree, and whether Focus replaces it.
- `tree.blood`: the tree of an archive, its version and the list of its files. `unpack.blood`: how it comes out of one.
- `beside.blood`: the folder where the next version is made ready and the one before waits; `begin`, `started`, `look_back`.
- `trial.blood`: the start of the new version before it takes the place of the other. `staged.blood`: a file beside
  the one it replaces.
- `update.blood`: `check` and `install`.

A release is published with `SHA256SUMS.txt`, `SHA256SUMS.txt.minisig` and the packages, under the
names that the Rust version reads. An image of the Rust version can update to this one. A folder of it cannot:
it looks for `focus` at the root of the archive, does not find it, says so and stays as it was.

## A tree

An archive is one folder, `focus-VERSION-linux-x86_64`: `bin`, `lib`, `share`, with its version in `share/focus/version`
and the list of its files in `share/focus/files`. A program that runs from `bin/focus` of a folder with that list can be
replaced, with the whole folder. Any other one was put there by a distribution or a build: the reader hears of the new
version and gets the address of its page, and nothing is written. One that runs from the store of Nix is told apart
(`is_from_nix`): the page has nothing for it, its configuration does.

The folder may also hold something of the reader, which would go away with the version before: the update is refused
before the download, with the name of that file (`Error.Foreign`).

## What the types forbid

- The text of a list can only be read once its signature was checked: `read_list` takes a `SignedText`,
  and `ReleaseKey.open` alone makes one.
- A file can only be installed once its digest is the one of the list: `Checked` comes out of
  `Staged.fill` alone.
- A file that is being written is `linear`: every way out of a function puts it in its place or removes it.

## Trust

The signature rests on `std.crypto` of Blood: Ed25519 and BLAKE2b, which nobody audited, as the header
of that library says. They are used on public data only, to check, never to sign. What was done about it:

- 4,000 signatures of the Rust library `minisign`, most of them with one altered byte, were read here
  and by `minisign-verify`: nothing is accepted here that it refuses. It accepts 200 that are refused
  here, all because the label `untrusted comment:` was altered, which no signature covers. 200 of the
  others are in `fixtures/minisign.tsv`, 80 good ones and 120 bad ones;
- a signature with any byte changed, a signature moved by the order of the group, a key without a
  secret, another key, another text and another comment are refused;
- the key is compiled in, and the list reaches Focus over the TLS of `curl`: to fool a wrong check,
  someone would also have to publish the release.

SHA-256, the archives and the decompression are Blood's too. An archive is read only after its digest
was found in the signed list, and no archive that is cut or changed makes the program stop. It can only make files and
folders inside a new folder: a link, a path with `..` or one that starts elsewhere refuses the whole archive, and so
does a file that its own list does not name.

## What happens when something stops

A tree is made ready in `.NAME-update` beside `NAME`, each file down to the disk. It is asked for its version, which
takes the libraries and the system that it needs: one that cannot answer changes nothing (`Error.Unfit`). Then the two
trees change place in one step of the disk (`renameat2`), so `bin`, `lib` and `share` are always of one version. A disk
that has no such step refuses, and nothing changes.

The version before waits until the new one shows its window. A new version that stops before that is found by its next
start, which puts the version before back and starts it. `beside_tests.blood` cuts the power at every write, flush and
rename of all this, on a disk that forgets what was not flushed: the tree that is installed is always whole and of one
version, and the next start leaves nothing beside it.

An image is replaced by a rename, after its bytes are on the disk. What a cut left beside it is removed one hour later at
the earliest, so that a second Focus does not take away the files of the first.

## What differs from the Rust version

- The whole tree is replaced, with the fonts and the libraries. It was the programs alone, one after the other.
- A new version is tried before it is put in place, and gives its place back when it does not get to its window.
- A folder that holds a file of the reader is told of, and left as it is.
- An image that is started through a link is replaced where it is, and the link stays.
- A program that was replaced while it ran is not replaced again: its path has no meaning any more.
- A path of the program that is not UTF-8 has no update from inside Focus.
- An archive that cannot be read is `Damaged`, not a failure of the disk.
- Linux on x86_64 only, as the releases.
