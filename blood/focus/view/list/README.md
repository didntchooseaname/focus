# `focus.view.list`

Rows, the row that the keyboard is on, and the bar beside them, for the panels that show a list. The panel knows what the rows say: it gives `rows` a function that draws one.

`List.wants(event)` tells whether the list does something with an input by itself, and `List.take(event)` does it: the arrows, the pages, the two ends, the wheel and the right button. Only the rows that show are drawn.

- `fill(len, cursor)` for rows of one height, `fill_spans(spans, cursor)` when some are higher.
- `row_under(event)` and `row_below(at, down)` find the row where the pointer is, or where it carries something.
- `drawn()` is the span of the rows that are drawn, for what a panel gets ready for them alone.
- `reach(text, now, names)` goes to the name that starts with the letters typed one after the other.
- `room(at)` is how high a row is, and `lines_in(text, width, most)` how many lines a text takes, for `fill_spans`; `room_of(text)` is how wide it is.
- `opens_a_tab(event)` tells whether an input asks for a new tab.

A row that can be carried gets no click of its own when `View.on_drag` is on it: the end of a drag that stayed on its row is the click.
