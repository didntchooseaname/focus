# Searching the notes

Times twelve searches in the notes of a folder. Both halves read the notes again from the disk for each
search, as the application does, with no limit of time. The Rust half is `focus-search` itself, as it
shipped, on the local branch `bench-gpui`, in `bench/search`; its `gen` command makes the folder up.

    blood build bench/search -o search && ./search DIR           # here
    cargo run --release -- gen DIR 5000                          # in bench/search on bench-gpui
    cargo run --release -- run DIR

Both find the same number of notes and of matches for each of the twelve searches.

5,000 notes, 7.8 MB, 23 December 2026. The machine was busy with other work (load 25 to 38 on 14 cores),
so the clock says little: from one run to the next the same search took up to four times longer. What a
program executes does not depend on the load:

| The whole program: open, index, 108 searches | Blood | Rust |
|---|---:|---:|
| Instructions, billions | 20.7 | 40.3 |
| Processor time, seconds | 13.5 | 22.9 |
| Most memory held, MB | 85 | 44 |

- At equal load the clock put both at the same level on searches that match most notes, 25 to 75 ms.
- A search that finds nothing takes 0.04 ms against 0.3: one scan goes over the names of all the notes.
- This program holds every parsed note unpacked, and every text while it indexes: that is where its
  memory goes. The application will read them from the packed snapshot of `focus.core`.

## Passages and misspelt words

The Blood half then times what the first version did not have: words in the same line, block or section,
and the nearest word. On 5,000 other notes, 18 MB, 25 December 2026, load 4 on 14 cores, the median of
nine:

| Search | Time |
|---|---:|
| `golden ticket` | 24 ms |
| `line:(golden ticket)` | 18 ms |
| `block:(golden ticket)` | 20 ms |
| `section:(golden ticket)` | 21 ms |
| The nearest to `kerberso` | 121 ms |

The nearest word is looked for by a second task, once a search has found nothing and the typing rests.
