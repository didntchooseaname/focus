# focus.system

What the window asks from the desktop: files to choose, addresses and files to open, notices to show.
Nothing here waits. The window keeps a `Desktop`, asks it, and hears later what came of it.

```blood
let desktop = Desktop.open(focus.dbus.session_socket())
let ask = desktop.choose(Choice { what: .Folder, title: "Open a vault" })?
if desktop.descriptor() is .Some(fd) { sh.fd(fd, .Rang(.Desktop)) }        // at each turn: it may be gone
for news in desktop.news() { .. }                                          // .Chosen { ask, paths }
```

- `desktop.blood`: `Desktop`, with `open`, `descriptor`, `news` and `close`; `News` and `Ask`.
- `choice.blood`: `choose`, a folder, files or a new file, in the window of `xdg-desktop-portal`.
- `opening.blood`: `open_address`, `open_file`, `open_document` and `show_file`.
- `notice.blood`: `notify` and `withdraw`, through `org.freedesktop.Notifications`.
- `theme.blood`: `follow_theme`, dark or light as the reader chose it for all programs.
- `motion.blood`: `follow_motion`, whether the reader asks all programs for less motion: `reduced-motion` of the portal, or else `enable-animations` of GNOME.
- `address.blood`: a path as a `file:` address, and back.
- `failure.blood`: `Error`, and its words in the language of the reader.

## What it promises

- `Desktop.open` never fails. Without a bus, files and addresses still open; the rest says what is missing.
- Each question gets one answer at most. When the bus goes, each one that waits has failed.
- An address opens when its scheme is http, https, mailto or tel. `opener_of` tells which goes to another
  application, for `open_elsewhere` once the reader said yes, and which never opens: a script, a file. What
  is checked is the address as a browser reads it, and that same one is opened.
- `open_file` never runs anything: a file of a vault that is not a picture, a sound, a video, a PDF or a
  plain text is shown in its folder. `open_document` is for what Focus wrote itself.
- An answer counts when it comes from the service that was asked, and nobody else.
- A file that was chosen and whose name is not text is a failure, never a file left out in silence.
- The theme is told when it is asked for, then when it changes, never twice the same. Nobody is believed but the
  portal: what says that it changed only makes Focus ask the portal again.
- `Motion` is told when the desktop asks for less of it, then when it changes. A desktop that does not say is one that lets things move.
- A notice shows its text as it is: tags are escaped for a server that reads them.

## Choices

- Files and addresses go through `xdg-open`, and through the portal `OpenURI` where that program is not
  there. A portal is often started without the `PATH` of the session, and then finds no program.
- `Desktop` stays on the thread of the window: a call is a few bytes on a socket, and a task would only
  add a second wait. It holds no lock, and the bus has 200 milliseconds to take a message.
- `ui.desktop` of Blood is not used: on Linux it answers `Unsupported`, and its calls wait.
- `xdg-open` has no descriptor to wait for. When it fails, the next `news` says it.
- The picture and the text of the clipboard are the work of `ui`.

## What differs from the Rust version

- A script, a `data:` and a `file:` are refused, where the question was asked for them too.
- A file that is not opened is selected in its folder, where the desktop has a file manager for it.
- The reader is told when the program of a file fails, and when there is no portal to choose a file.
- Notices of the desktop are new.
- The theme of the desktop is followed while the window is open. It was read once, when the setting was applied.

## Tests

The services are played by the test, at the other end of `Bus.pair` or on a bus of its own from
`focus.private_bus`. No test shows a window or a notice, and none reaches the bus of the session.
