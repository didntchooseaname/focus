# focus.keyring

Where Focus keeps its secrets: the keys of the providers, the tokens of the servers, the variables of the
tools. The package has the service and nothing of how it is done, so that those who need a secret get no
right to open a socket or to start a program.

```blood
if Keyring.keep([("service", "focus"), ("account", "docs")], "Focus: docs", key) { .. }
let key = Keyring.find([("service", "focus"), ("account", "docs")])
```

- `Keyring`: `find`, `keep`, `remove` and `available`. A function may wait for the desktop, and for the reader
  when the keyring is locked: call it from a task, never from the window.
- `Keyring.Memory`: for tests, which never touch the keyring of the session.
- `Keyring.Missing`: a session without a keyring.
- `focus.desktop_keyring.Session`: the keyring of the desktop. The root of the program gives it.

A refusal says yes or no, so that a secret is never in an error or a log. `remove` answers false when a
secret may be left: nobody then believes it is gone.
