# The whole application

Times two builds of Focus as a reader uses them: they open a vault, type in a note, scroll, call the palette
and search. The vault is made up: 10,000 notes of 34 MB in all, and two long notes.

    blood build focus/app --opt 3 -o focus                       # here
    ./run.py make VAULT                                          # in bench/app
    ./run.py measure VAULT out.json blood=focus rust=rust:PATH   # five rounds, 50 minutes
    ./run.py table out.json

A build made from a profile of its use takes one that counts first, and `train.py`, which uses it for two minutes on
other notes than those that are measured:

    blood build focus/app --opt 3 --lto thin --pgo=generate=DIR -o focus-counting
    ./train.py focus-counting ../../../fixtures/demo-vault
    llvm-profdata merge -o app.profdata DIR/*.profraw
    blood build focus/app --opt 3 --lto thin --pgo=use=app.profdata -o focus

The name of the C compiler has to end in `-clang` (`BLOOD_CC`), or Blood drops both options without a word.

## How it is measured

- Each program has a compositor of its own that shows on no screen, 1600 by 1000, no network, and a home, a
  configuration and a copy of the vault of its own. The keys and the wheel come from the compositor. No program
  can reach the desktop of the machine: neither its Wayland nor its X11.
- **Work** is in millions of instructions of the program (`perf`, without those of the system), which the other
  work of the machine hardly changes. Times are by the clock, and do change with it.
- The kernel takes a limited number of samples a second and holds the count back beyond it, which hides a part of the
  heavy moments. `run.py` takes few enough of them, and `table` says how many times it happened: it has to be none.
- **Drawing** is apart: there is no graphics card here, so a renderer in software (lavapipe) stands for it. Its
  work says how much a card is asked for, and not how long one takes. It weighs on every time by the clock.
- A time to a frame goes from the key to the next picture that the window gives the compositor.
- "First opening" has no cache, and the files are in memory already. The other parts start from what it left, with
  no note open.

## 24 December 2026

Ryzen 7 PRO 4750U, 14 threads, nothing else at work: the load was 1 or 2, and 5 at the start. Medians of three rounds,
in turns; in brackets the least and the most.

- Blood: 0.0.22, the program that `tools/build.sh` makes, some hours before 0.7.0.
- Rust: the version that is installed, of 23 December, on gpui, compiled from a profile with the whole program optimised
  at once.

| | Blood | Rust |
|---|---:|---:|
| **First opening**: first picture | 0.79 s (0.78 to 0.99) | 1.31 s (1.27 to 4.79) |
| every note read and searchable | 1.3 s (1.3 to 1.5) | 1.4 s (1.4 to 4.9) |
| work until it rests | 10,134 M | 27,942 M |
| drawing until it rests | 3,854 M | 4,712 M |
| **Later opening**: first picture | 0.25 s (0.22 to 0.26) | 0.43 s (0.42 to 0.44) |
| every note searchable | 0.3 s (0.3 to 0.4) | 0.6 s (0.5 to 0.6) |
| work until it rests | 1,610 M | 2,292 M |
| work of the thread of the window until its first picture | 424 M | 462 M |
| drawing until it rests | 548 M | 850 M |
| **Memory** at rest after the first opening, RSS / PSS | 271 / 231 MB | 279 / 237 MB |
| at rest after a later one | 226 / 187 MB | 251 / 209 MB |
| with the note of 200 lines | 251 / 209 MB | 266 / 223 MB |
| with the note of 10,000 lines | 257 / 214 MB | 277 / 235 MB |
| **A letter**, 200 lines, in the title | 8.1 M | 16.1 M |
| at the end | 8.4 M | 8.8 M |
| 10,000 lines, in the title | 9.7 M | 108.0 M |
| at the end | 10.8 M | 25.2 M |
| to its picture, 200 lines, at the end | 4.2 ms (3.7 to 4.5) | 12.0 ms (11.7 to 12.0) |
| to its picture, 10,000 lines, at the end | 5.0 ms (4.7 to 5.1) | 15.3 ms (13.4 to 15.6) |
| drawing for a letter, 200 lines, at the end | 1.4 M | 153 M |
| once the typing stops, 200 lines, in the title | **168 M** | 146 M |
| at the end | 170 M | 204 M |
| once the typing stops, 10,000 lines, at the end | 278 M | 1,470 M |
| **Scrolling**, a picture | **8.9 M** | 7.9 M |
| a notch of the wheel | **65 M** | 22 M |
| from a picture to the next | 17 ms | 45 ms (45 to 46) |
| drawing for a picture | 68 M | 142 M |
| **Palette**, opening | **70 M** (56 to 82) | 68 M (62 to 72) |
| to its picture | 17 ms | 25 ms (16 to 27) |
| a letter | 14.4 M | 16.4 M |
| a letter to its picture | 7.0 ms (6.4 to 7.2) | 12.0 ms (11.5 to 13.0) |
| drawing for a letter | 18 M | 200 M |
| **Searching** two words that every note has: whole answer | **0.5 s** | 0.1 s, a part |
| **Size** of the program, without the names for the reports of errors | 27.3 MB | 68.4 MB |

Bold is where Blood loses.

The program of 0.7.0, measured the same evening in two rounds against the same Rust version, gives the same: the first
picture after 0.87 s (0.80 to 0.93) against 1.41 s, and after 0.24 s against 0.44 s at a later opening, a letter to its
picture in 4.5 ms against 12.0 ms, and in 4.7 ms against 14.3 ms in the note of 10,000 lines. The work is the same within
7 %, but for the opening of the palette, 82 M against 71 M. The sizes are those of 0.7.0.

- A notch of the wheel glides here over more than twice as many pictures (438 against 165 for the same wheel), which is
  why it does more work, and not a loss of speed.
- A search that runs out of time shows what it has, then reads the vault to the end once the typing rests. The Rust
  version stops at 40 ms and gives the counts of the part that it read as those of the whole, so their work is not
  compared.
- The kernel held the count back once, in the first of the three first openings of Blood. The two others give the same
  work within 2 %.
- The first of the three first openings of the Rust version took 4.8 s, and the others 1.3 s.
- Memory has that of the renderer in software, in both. A real graphics card was not measured.
- The program of `tools/build.sh` keeps names for the reports of errors: 33.6 MB. Beside it stand `focus-mcp` and, for
  Blood, the library that draws (9.3 MB) with the fonts and icons (9.5 MB), which are in the program in the Rust version.

**What a profile would bring**, measured the same day: 6 % less work for the first opening, 13 to 14 %
for a letter in a short note and 9 % for a scrolled picture, for two builds of 8.5 minutes in place of one of 4. The
program that is delivered has none.
