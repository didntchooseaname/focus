# focus.link

How another program of the same user talks to the open application. The MCP server asks, and so does a second
launch of the application. The window answers. One line of JSON goes each way, over a Unix socket, and then the
connection is over.

- `message.blood`: `Request` and `Answer`, and the limits of a request. `arrival.blood`: what a launch was given.
- `place.blood`: `socket_of(vault)`, where the application that shows this vault listens, and
  `socket_of_launches(folder)`, where the one that has its settings in this folder hears of other launches.
- `ask.blood`: `ask(socket, request)`, for the program that asks. It waits 5 seconds at most, and 10 for a line
  that is captured, because the window writes it before it answers.
- `entrance.blood`: `enter(socket, arrival)`, for a launch. It is the first one, or gives what it has to the first.
- `listener.blood`: `Listener`, for the application. It has no task of its own.

## In a window

```blood
let link = Listener.open(socket_of(vault) ?? return)?

// each turn, in the function that declares what to wait for
for descriptor in model.link.descriptors() { sh.fd(descriptor, .Link(descriptor)) }

// on the message .Link(descriptor)
for call in move model.link.ready(descriptor) {
    let answer = model.answer_to(call.request)
    let _ = model.link.answer(move call, answer)
}
```

A `Call` is linear, so a request that nobody answers does not compile. Declare the descriptors anew
each turn: a connection that is over leaves the list at once, and its number is not used again
before a turn went by without it.

`ready` never waits. `answer` waits a tenth of a second at most, and only for a caller that does not
read what it asked for: it then says so. The listener keeps 8 callers. One that did not finish its request after 5
seconds leaves its place to the next. One whose request is with the window keeps its place.

## One window for the settings

```blood
let entered = try enter(socket_of_launches(folders.config) ?? .., arrival)
match move entered {
    .Ok(.Some(listener)) => // the first launch: `ready` brings `.Arrive` and `.Capture`
    .Ok(.None) => // the first launch has it all: this one ends
    .Err(why) => // no other launch can be reached: this one opens its window all the same
}
```

- Answer `.Arrive` with `.Done` at once, before the files are opened: the other launch waits for it.
- Answer `.Capture` with `.Written(path)` once the line is on the disk, `.NoVault` when the window shows none, or
  `.Failed(why)`. After `.NoVault` the terminal writes the line itself.
- The token of an `Arrival` is what a desktop needs to let the window come to the front. One that looks odd is
  dropped, and the files open all the same.
- A launch has 256 files, 16 addresses of 64 KiB and 256 KiB in all, at most. A line that is captured has 64 KiB.

## Who can talk

- The socket is in `$XDG_RUNTIME_DIR/focus`, a folder that is made or put at `0700`. Only its owner
  can do that, so the folder of somebody else is refused. The socket is at `0600`, whatever the umask.
- Both sides ask the system who is at the other end, and refuse another user.
- A socket that a program left behind is replaced. Any other file in the way is kept, and refused.

## Unlike the version in Rust

- `Reload` is new. An older application says that it cannot read it.
- The limits of a request are applied by the listener, so the window gets no request beyond them.
- Launches use the same listener as the MCP server. One that is slow holds no other up: the version in Rust heard
  them one after the other.
- Two launches at the same time, or one that starts as the window closes, try again up to three times. One of them
  could be left without a window or without its files.
- What cannot be opened is not lost: a launch that the first one refuses opens a window and says why.
