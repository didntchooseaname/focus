# focus.arrange

Lays out the graphs of a window on a task of its own. The window asks, draws what it is told, and never waits.

```blood
let a = focus.arrange.Arranger.new()?
// in a task: a.serve()
a.open(vault.reader(), root, .Some(cache))           // the folder of the cache of this vault
a.ask(.Whole, .Show(focus.arrange.Wanted { scope, forces }))
a.catch_up()                                         // the vault changed
for news in move a.news() { .. }                     // once a.descriptor() can be read
```

- There are two graphs, `Chart.Whole` and `Chart.Near`, and they move at the same time.
- `Told.Drawn` is another graph. `Told.Moved` has new places for the same one, about 60 times a second while it
  moves, and at most two that the window has not seen. A graph at rest costs nothing: the task sleeps.
- A drawing has a number. What is asked about another one, such as a node held in a graph that is gone, does
  nothing.
- When the vault changes, the nodes start from where they were, and new ones come beside what they are linked
  to. When the change does not touch the graph, nothing is told.
- The places of the whole graph are written each time it comes to rest, in `graph-positions.bin` in the cache.
  `forget` empties that file, lays out again what shows, and touches nothing else.
- `Order.Film` waits for the graph to be at rest, then gives how it grew. The date of a note is its property
  `created`, else the birth of its file, else its last change.

## What differs from the Rust version

- The first drawing comes after at most 120 ms, with its shape, in place of a cloud that unfolds.
- A graph that did not change is not laid out again, so writing in a note does not make the graph move.
- The small graph around a note is laid out by the same task, and follows the vault in the same way.
