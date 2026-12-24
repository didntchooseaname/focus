# focus.atspi

The window as the screen readers of Linux read it, over AT-SPI. No C library: it speaks through `focus.dbus`.

```blood
let bridge = Bridge.open(focus.dbus.session_socket())   // does not wait, and never fails
bridge.receive()                                        // when one of `descriptors()` rings
if bridge.wants(stamp) { bridge.show(stamp, stand, scene, paper) }
for deed in bridge.work() { .. }                        // what the readers do in the window
while bridge.awaited() is .Some(row) { bridge.tell(page.heard(row, window)) }
```

- `bridge.blood`: `Bridge` finds the bus of the readers, joins the registry, answers the calls and tells what changed.
- `scene.blood`: `Scene.read` makes a tree of `Thing`s from what the toolkit knows of its nodes (`ui.app.HeardWindow`).
- `note.blood`: `Paper` is the page: how many bytes each passage has, where the caret is, what is selected. The passages
  are asked of the owner one by one, only those that a reader wants.
- `changes.blood`: the events between two turns: what has the keyboard, the caret, what is typed, what is chosen, the
  messages.
- `answers.blood`, `answers/`: what a call is answered. `role.blood` has the numbers of AT-SPI, `address.blood` the paths.
- `world.blood`: the window and the page together, and `Deed`, what a reader does.

## What it promises

- A window that nobody listens to is not looked at: `is_busy` is false until a reader is there and asks for events, and
  a letter costs then what it did without this package.
- A passage keeps its number while the note changes around it, so that a reader stays where it was.
- Readers never hold the window: it waits for their next question for 3 ms at most, and answers 400 of them in a turn.
- A bus that is lost is looked for again. Without a reader there is none, and the first reader that starts it is heard.

## Choices

- The groups that only place things are left out. A row, a choice or a message has all its words as its name.
- A field that keeps the keyboard while a list under it is gone through tells the row that is chosen
  (`ActiveDescendantChanged`). The entries of a menu get the focus themselves.
- The marks of a paragraph come and go with the caret. They are read there, and are not told as something typed.
- Places are in the window: Wayland does not say where the window is.
- A reader selects and writes in the fields, and only selects in the page, where an edit goes through the keyboard. In
  the field of a secret it hears marks, and `Copy`, `Cut` and `Paste` are refused everywhere: a reader has its own.

## What it does not do

- A key is not held until the reader has answered. Where the compositor does not give the keys to the readers by itself
  (`org.freedesktop.a11y.Manager`, which Sway and Hyprland do not have), the commands of a reader that are keys do not
  work in this window. What it says of the window does.

## Tests

`bridge_tests.blood` plays the reader on a bus of its own (`focus.private_bus`). `focus/app/check/readers.sh` does it
with the window, a real keyboard and another program.
