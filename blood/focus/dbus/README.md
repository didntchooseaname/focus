# focus.dbus

A client of D-Bus: calls and signals through the bus of the session, over its socket. No C library.

```blood
let bus = Bus.open(session_socket() ?? fail Error.NoBus)?          // does not wait
defer Bus.close(move bus)
let answer = bus.ask(Call { to: "org.x", path: "/org/x", interface: "org.x", member: "M", body: [.Text("a")] }, within)?
```

- `bus.blood`: `Bus`. A task uses `ask` and `await`, which wait, for a time that the caller gives. A window
  uses `call`, waits for `descriptor` with `Shell.fd`, and takes what came with `receive`.
  A service answers with `reply` and `refuse`, and `send` sends a signal. A task that serves sleeps in `wait`.
- `message.blood`: `Call`, `Message` with its `Purpose`, and `Serial`, the number that an answer repeats.
- `value.blood`: `Value`, with `options` and `texts` to make the usual ones, and `option`, `inside`,
  `as_str`, `as_strs`, `as_u32`, `as_bool` to read them. `signature.blood` has the types, `wire.blood` the bytes.
- `address.blood`: `session_socket`, where the bus of this session is.
- `failure.blood`: `Error`. `is_absent` tells a service that is not there from one that refuses.
- `inbox.blood`: the messages in a stream, wherever its pieces are cut.

`Bus.pair` gives two ends joined without a bus. A test plays the services with the second one, on one
task and without a program.

## What it promises

- Whatever comes is a message or a failure: lengths, places, zeros, texts, names and depth are checked, and a
  message has 4 MiB at most. Nothing traps.
- What the format cannot hold is `Unwritable` and nothing is sent: a text with a zero byte, a list of several
  types, a name that is not one.
- `Value` has no `Show`: it may be a secret. The bytes of a message are wiped once it is sent or read.
- A bus that does not read for 200 milliseconds is `Lost`, and gets nothing more: what follows a part of a
  message could not be read.

## Choices

- `bind` is not used: a type of D-Bus is known when a message is read, and its places depend on what
  comes before.
- Descriptors are not taken nor sent: `std` has no way to pass one over a socket. A message that has some
  is read without them.
- The greeting and the first call are sent together, so that opening waits for nothing.
- An address without a path (`unix:abstract=`, `tcp:`) is not one that is known: `session_socket` gives nothing.

## Tests

The bytes of three messages, in both orders, come from `jeepney`. The tests of `bus_tests.blood` use a
`dbus-daemon` of their own, which `focus.private_bus` starts in a temporary folder: it knows no service,
starts none, and is not the bus of the session.
