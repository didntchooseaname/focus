# focus.graph

The graph of a vault: which notes and links it holds, the forces that place them, and the film of how it
grew. It knows no window. `focus.arrange` has it at work on a task, and `focus.view.graph` draws it.

- `graph.blood`, `build.blood`: `Graph.of(snapshot, scope)` gives the notes, the tags, the files, the
  missing notes and what links them, whole or around one note.
- `groups.blood`: the groups that give the nodes their color, by folder or by tag, and that a reader can
  hide. A hidden group is still in the list, to be shown again.

- `tree.blood`: points along a Hilbert curve, in blocks of eight, with cells above them. It adds up the
  forces between all the nodes, eight nodes at a time, and finds nodes by place.
- `numbers.blood`: the small sums that the loops of these two must have in place, not behind a call.
- `layout.blood`: `Layout` moves the nodes until they are at rest. The places are the same to the last
  bit whatever the number of threads.
- `growth.blood`: `Growth` gives the place of each node for any number of births.
- `births.blood`: `Graph.births` gives the order of these births from the dates of the notes.
- `places.blood`: `Places` keeps where the nodes are, for the next graph and the next run.

## What differs from the Rust version

- The growth is a formula in place of a second simulation. It plays backward, stops anywhere, ends on
  the exact places of the layout, and needs a graph at rest to start from.
- Nodes added to a graph at rest move alone, as before; the others do not move by a bit.
- A note that is renamed keeps its place: places go by the number of the note while the vault is open, and
  by its path only in the file. The file is the one of the Rust version, so both can be used in turn.
- What a filter hides keeps its place, and is found there when it shows again.
- An edge knows how many links it stands for.
- Colors are a part of the graph: the folders at the root of the vault, or the tags, the largest first.
- A group can be hidden by its name, whatever gives the colors. The Rust version hides folders only.
