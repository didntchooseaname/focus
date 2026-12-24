# gpui and Blood, same window

`blood/bench/toolkit/` and its twin written for gpui draw the same window: 6 tabs, a tree of 1,000 rows, a note of 2,000 rows in six kinds (heading, link and code, list, table, code block, task), an outline of 40 rows and a status bar, at 1600x1000, in the fonts of Focus. Both rebuild their view on every frame. This measures the toolkits, not Focus.

```sh
bench/toolkit/compare.sh --rounds 3
```

gpui is a Rust library, so its side of the comparison is Rust. It is on the branch `bench-gpui`, which is not published, with the Rust version of Focus; `compare.sh` takes it from there, builds both programs in `target/toolkit/` and runs them on a headless Hyprland output. `BENCH_BUILD_ONLY=1` stops before the windows.

`run.py` runs each program for 60 and for 300 frames and divides the difference by 240, so the startup does not count, and the two programs take turns.

## Results

Ryzen 7 PRO 4750U, Hyprland, 60 Hz, 2026-12-23, medians of 2 rounds, load average about 11 from other work. Blood 0.0.19 with the changes of `blood/pkg/FOCUS-PATCHES.md`; gpui 0.3.0 with the Focus patches, thin LTO.

| | gpui | Blood | Blood as published |
|---|---|---|---|
| Instructions a frame, still | 7.39 M | 3.26 M | 10.08 M |
| Instructions a frame, scrolling 8 px | 8.26 M | 3.65 M | 10.36 M |
| Instructions to start and quit | 544 M | 589 M | 572 M |
| Peak resident memory | 74 MiB | 81 MiB | 80 MiB |
| Proportional memory (PSS) | 62 MiB | 62 MiB | 61 MiB |
| Program size | 21.4 MB | 1.0 MB, uses the system's wgpu, HarfBuzz and FreeType | the same |
| Frames presented over 300 | 301 | 301 | 301 |

The last column is an earlier run of the same day, before the changes to `ui`.

Instructions are those of user space over all threads; they repeat within 1 % whatever the load. Processor time does not: under this load the same program varied by a factor of two, so it is not in the table and has to be measured on an idle machine. Both programs hold 60 frames a second here.
