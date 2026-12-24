# Laying a graph out

Moves the nodes of a made-up graph until they are at rest: two links a node, one of them to one of a few
busy nodes. The Rust half runs the layout of `focus-graph`, as it shipped, on the same graph; it is on
the local branch `bench-gpui`, in `bench/graph`.

    blood build bench/graph -o graph && ./graph 10000            # here
    cargo run --release -- 10000                                 # in bench/graph on bench-gpui

23 December 2026, on a machine busy with other work (load 38 on 14 cores), so the clock is left out.
Both take 270 to 300 steps and end on a graph of the same size, within 4 %.

| Nodes | Instructions, Blood | Rust | Processor time, Blood | Rust |
|---:|---:|---:|---:|---:|
| 2,000 | 1.1 G | 3.5 G | 0.5 s | 1.9 s |
| 10,000 | 6.8 G | 23.2 G | 2.9 s | 8.8 s |
| 50,000 | 38.0 G | 128.0 G | 20.1 s | 47.5 s |
