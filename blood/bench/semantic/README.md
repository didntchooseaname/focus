# Finding notes by their meaning

Times what `focus.semantic` and `focus.meaning` do by themselves: the vectors are made up from the text,
in place of those of a model, so that both halves get the same ones for the same passage.

    blood build bench/semantic -o semantic
    ./semantic make NOTES 10000                  # made-up notes, six passages each, 44 MB
    ./semantic vault NOTES CACHE 20 100          # their index, 20 letters, 100 questions
    ./semantic off NOTES CACHE 20                # the same without the task: what the vault costs
    ./semantic index 5000 200                    # the index alone, without notes or task

`count`, of `bench/toolkit` on the local branch `bench-gpui`, gives the instructions. What a letter costs is
the difference between a run with letters and one without, less the same difference with `off`. The Rust half
runs `focus-semantic` as it shipped, with the same vectors, on the same notes.

## The whole task

10,000 notes, 60,000 passages, vectors of 768 numbers, 24 December 2026, four threads at most. The machine
was busy with other work (load 22 to 26 on 14 cores), so read the instructions first: they are those of the
program, without those of the system.

| | Blood | Rust |
|---|---:|---:|
| Making the index, without the vectors | 1.5 G | 3.0 G |
| Making the vectors of this bench | 1.4 G | 1.2 G |
| Making the index, by the clock | 1.2 s | 1.2 to 1.5 s |
| One letter in a note | 18 M | 46 M |
| Passages that a letter has read again | 1 | 6 |
| One letter, by the clock, with 1.2 s of quiet before | 1.26 s | 1.95 s |
| One letter, time of the system | 0.04 s | 0.57 s |
| A question | 73 M | 244 M |
| Starting with the index made before | 26 M | 70 M |
| Most memory held, once started | 19 MB | 108 MB |
| Most memory held, after 100 questions | 65 MB | 108 MB |

- Both ask for the same 60,000 passages: the sums of the hashes of their texts are equal.
- Over 100 questions the sums of the scores agree to four digits, but not all the passages found are the same.
  A question is made of bytes here too, so two that are nearly equal can change places; this was not checked
  one by one.
- With a real model the vectors take nearly all the time: 5 ms for a passage would make it five minutes. The
  figure that counts then is the number of passages, which is why a letter asks for one.
- The Rust version writes the whole index, 47 MB, after each letter. Here it is written when there is enough
  that is new.

## The index alone

5,000 notes, 30,000 passages, 200 questions. The Rust half was measured on 23 December 2026 at load 42, and
this one again on the 24th at load 23 to 27: only the instructions can be compared.

| | Blood | Rust |
|---|---:|---:|
| Instructions of the whole run | 8.1 G | 29.7 G |
| A question, by the clock | 8.5 to 9.3 ms | 30.8 ms |
| Opening the index | 0.7 ms | 69 ms |
| Keeping the vectors | 111 to 153 ms | 289 ms |
| Saving | 337 to 352 ms | 373 ms |

Both find the same notes: the sums of the scores agree to five digits. The index stays in its file, sixteen
numbers are compared at a time, and eight are made into bytes at a time.
