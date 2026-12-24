# A note on its page

What a gesture costs on the page of a note, with the frame that shows it. The notes are those of the
frame bench of the gpui version, line for line, and so are the gestures: a letter typed in the middle, and
40 points scrolled. The Rust half is `frame_costs` in `app/src/frame_tests.rs`, on the local branch
`bench-gpui`.

    blood build bench/page -o page && count ./page key 200 10000     # then with 0 in place of 200

`count` is `bench/toolkit/count.c`, on the same branch. A gesture costs the difference between the two
runs, divided by 200.

Millions of instructions for each gesture, 23 December 2026:

| Gesture                              | Lines  | gpui  | Blood |
|--------------------------------------|-------:|------:|------:|
| a letter typed                       |    200 |   8.9 |   2.1 |
| a letter typed                       | 10,000 |  14.5 |   2.4 |
| the pause after a letter             | 10,000 | 110.9 |     0 |
| a line cut in two                    | 10,000 |     - |   3.6 |
| scrolling                            | 10,000 |   9.5 |   1.5 |
| a frame where nothing moves          | 10,000 |     - |   1.5 |
| a block carried to another place     |    200 |     - |   2.6 |
| a block carried to another place     | 10,000 |     - |  10.1 |

A block that is carried shows the note as it would be at each place: 0.3 ms of work before the frame for
200 lines, and 2.5 ms for 10,000. The gpui version draws a line there, and was not measured.

The two do not count the same thing, on both sides:

- The gpui window also holds the tree, the tabs and the outline, most of which it keeps from one frame to
  the next. The Blood window holds the page alone. The bench of the toolkits compares two equal windows.
- The gpui figures leave out what the graphics driver does, as that bench has no window. The Blood ones
  hold it, with the thread that waits for the compositor.

After a pause the gpui version reads the whole note again. The Blood page reads the changed part again at
each letter, and has nothing left to do.

Opening the note of 10,000 lines, reading and laying out what shows: 21 to 28 ms, on a machine busy with
other work (load 35).
