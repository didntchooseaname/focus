# focus.desktop_keyring

The keyring of the desktop, as a layer of `focus.keyring`: `org.freedesktop.secrets` over `focus.dbus`,
which GNOME, KDE and KeePassXC offer.

```blood
provide { focus.desktop_keyring.Session(focus.dbus.session_socket()) } { .. }          // at the root
```

## What it promises

- A secret goes from this process to the service over a socket. It is on no command line, in no file, in no
  log and in no error: a refusal says yes or no.
- What `secret-tool` or an earlier Focus kept is found, and what is kept here is found by them. A secret
  that is kept takes the place of each one with the same attributes, whatever else they have.
- A locked keyring asks the reader through the desktop, who has two minutes. Without an answer the secret
  is not found, and nothing changes.
- `available` asks nothing of the reader.
- `remove` answers false when a secret may be left, so that nobody believes it is gone.

## Choices

- The session is `plain`: the service gets the secret as it is. The other kind hides it from a program that
  watches the bus of this user, which could ask the keyring itself, and rests on cryptography of Blood that
  nobody audited.
- Each question opens a connection and closes it. Questions are rare, tasks share nothing, and a keyring
  that starts again is found again.
- The reader is waited for once the desktop asks. The program `secret-tool` was stopped after two seconds,
  and took the question off the screen with it.

## Tests

The test plays the service on a bus of its own (`focus.private_bus`), locked or not, with a reader who agrees
or declines. The keyring of the session is never asked. By hand, on a bus and in a home of their own, the
daemon of GNOME and `secret-tool` were tried in both directions: each finds what the other keeps.
