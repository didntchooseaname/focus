# focus.view.pdf

The viewer of a PDF document of the vault: its pages one under the other, its words to choose, to copy and to find, its
links and its outline. `focus.papers` reads the document on a task, and this panel says what it needs.

- `Panel.open(root, path)` makes a viewer that asks for nothing before `resize`. `resize`, `take(news, window, m)`,
  `update(msg, m)`, `reload` and `follow(path)`, for a file that has another name, give what the panel wishes: `Need`
  (`Library.want` with the seat of the panel), `Clip`, `Open` an address, `Attend`.
- `close(window)` gives the pictures back and keeps the place: a tab that does not show rests (`is_at_rest`), and `resize`
  shows it again where it was. `spot()` is that place, a page from 0 and the points above; no points is the start of it.
- `Panel.seek(query)`, `seek_beside(way)` and `found()` are for the bar of the window that looks for words.
- `Panel.outline()`, `entry_in_sight` and `go_to_entry` are for the panel of outlines, whose `openings()` says when to read
  it again. `go_to_page` counts from 1. `facts` is for the foot of the window, `chosen` for the bar that looks for words.
- A page is painted in parts of 2,048 pixels, at most 48 million pixels at a time, which is 192 MiB.
- A screen reader has each page that is near as a document, with its first 8,000 letters.
- `panel.blood`: the state, and what is asked for. `layout.blood`: where each page is. `finding.blood`: what is found and
  chosen. `deeds.blood`: the keys, the wheel and the pointer. `view.blood`: the drawing.

## The keys

| Keys | What they do |
|---|---|
| Up, Down, Page Up, Page Down, Space, Shift Space, Home, End | go through the document |
| Left, Right | the page before, the next one; sideways when the page is wider than the view |
| `+`, `-`, Ctrl and the wheel | larger, smaller, around the pointer |
| `0`, `1`, `2` | all of the page, its own size, the width of the view |
| `n`, `p` | the next page, the page before |
| Ctrl A | choose the words of the page |
| Ctrl C, Ctrl Insert | copy the words that are chosen |
| Escape | choose nothing |

Two presses choose a word, three a line, and Shift with a press goes on from what is chosen.

## What differs from the Rust version

- What is chosen and copied can go over any number of pages: those that do not show are read for it.
- A phrase is found over the end of a line and over a hyphen there.
- The pages stay where they are while they are painted again at another size: the ones from before show until then.
- Three presses choose a line, Shift with a press goes on, and Ctrl A chooses a page.
