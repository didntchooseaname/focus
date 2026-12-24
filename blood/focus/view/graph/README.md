# `focus.view.graph`

The graph of the vault in the middle of the window, and the small one of a note at the side. It follows the
rule of `../README.md`. `focus.graph` makes the graph and `focus.arrange` lays it out on a task.

- `panel.blood`: what the panel holds, its messages, its wishes and `update`. `moving.blood`: what moves from
  one frame to the next, what stands out, and `settle`. `camera.blood`: from where the reader looks.
- `pointer.blood`, `keys.blood`, `finding.blood`, `filming.blood`: what the reader does.
- `picture/`: the lines, the marks and the names of a frame. `colors.blood`: the colors of the groups.
- `view/`: the panel around the picture: the search, the colors, the film, the settings and the menu.

## For the window

- `Panel.new(.Whole)` for the tab, `Panel.new(.Near)` for the side. `configure` when the settings change,
  `set_note` when another note is open, `show` and `hide` when the panel comes and goes.
- `Wish.Arrange` goes to `Arranger.ask` with the chart of the panel, and each `Told` about this chart to
  `Panel.hear`. A film, the search and the drag of a node go the same way.
- `Wish.Again` asks for `Msg.Frame` in about 16 ms. It has to be sent for good: the panel waits for it before it
  asks again. A graph at rest asks for nothing.
- `Wish.Look` is answered by `Panel.found` with the same number, from the index of the vault. The names are
  matched before that, in the panel.
- `settle(size, mode)` comes once per frame, after the messages and before `panel` and `over`. `size` is the
  room of the panel in points.

## How much a frame may cost

A graphics card draws the whole box around a line, so some thousands of long lines are more than a card can do
in time, and the system then resets it. A frame has at most 20,000 lines and eight million square points of such
boxes. When there are more, the shortest and the strongest are drawn, those near the limit are faint, and all
of them come back as the reader comes nearer.

What the thread of the window does for one frame, with a made-up vault of 10,000 notes and 20,114 links that all
show, in a window of 1400 by 900 points. A graph at rest has no frame at all.

| Frame | Instructions |
|---|---:|
| The window is drawn again and the graph did not change: the toolkit alone | 19 M |
| The graph is dragged, and a part of it is out of the window | 16 M |
| The graph is zoomed | 28 M |
| All the nodes move | 36 M |
| The pointer goes from node to node | 36 M |

Measured on 24 December 2026 with a renderer in software and a load of 25 on 14 cores: the panel took 4 to 8 ms
of a frame at the middle. The time of a graphics card was not measured, and the Rust version has no such figure.

## What differs from the Rust version

- Five colors that everyone tells apart, in both themes, by folder, by tag or none. The list of the colors is
  the way to hide a group, and pointing at one has its notes stand out.
- What a node is shows in its shape: a disc for a note, a square for a tag, a ring for a note that does not
  exist.
- No name is over another or over a node. The notes with the most links are always named, and more names come
  with the zoom.
- The pointer, the keyboard and the search light what matters and fade the rest, without a jump.
- The arrows go to the nearest linked node on that side, or to the nearest one. Enter opens, Ctrl+Enter opens
  in a tab, Shift+F10 has the menu, Home goes to the open note. A screen reader hears the node and its links.
- Letters typed on the graph search in it, by name at once and in the text of the notes just after. Enter goes
  from match to match, and one button keeps the matches only.
- `+`, `-` and `0` zoom, Shift and the arrows move the view, a double press on the ground shows it all. Escape
  takes one thing back at a time.
- The film has a date and a slider: it goes both ways and stops anywhere. It keeps its speed for the next one.
- The forces change while their slider moves, and are kept once it is let go.
- A panel without a graph says why: no note is open, the note is alone, the vault is empty, or all is hidden,
  with a button to show it.
- The small graph goes one to three links away, has the arrows of the links, and a button to the whole graph.
- With reduced motion nothing slides or fades.
- The tools, the card of the settings and the film get narrower with the graph, down to 300 pixels, and the list of the colors tells
  how many notes have none of the five.
- There is no map in a corner: `0` shows the whole graph, and the camera slides back.
