# Finding a note by its name

Times one search over 100,000 made-up notes, from nothing (no narrowing from the text typed before),
for the 50 best. The Rust half is on the local branch `bench-gpui`, in `bench/palette`: it is the loop
of `focus-search` around `nucleo-matcher`, over the same notes. Both find the same number of notes for
each text.

    blood build bench/palette -o palette && ./palette 100000     # here
    cargo run --release -- 100000                                # in bench/palette on bench-gpui

Best of nine rounds, in milliseconds, 23 December 2026, on a machine busy with other work (load 16):

| Typed           | Notes found | Blood, one thread | Rust, one thread | Rust, eight threads |
|-----------------|------------:|------------------:|-----------------:|--------------------:|
| `k`             |      32,887 |               6.0 |             17.4 |                 5.2 |
| `krb`           |      12,120 |               6.1 |             17.4 |                 4.7 |
| `kerbgold`      |         538 |               5.7 |             14.7 |                 4.3 |
| `reseau`        |      11,952 |               6.5 |             19.5 |                 4.7 |
| `elev priv`     |       2,111 |               7.0 |             25.4 |                 5.7 |
| `red_team/gold` |       1,827 |               5.6 |             41.2 |                10.3 |
| `zzzz`          |           0 |               5.7 |             14.0 |                 4.1 |

The Blood side stays on one thread: it takes about what Rust took on eight, and leaves the others alone.
The two do not score alike (`fuzzy` follows `fzf`, `nucleo` has its own weights), so the order of close
matches can differ.
