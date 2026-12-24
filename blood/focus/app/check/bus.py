"""A small client of D-Bus, for the programs that play the desktop: enough to answer Focus and to ask it."""
import os, socket, struct

CALL, RETURN, ERROR, SIGNAL = 1, 2, 3, 4
PATH, INTERFACE, MEMBER, REFUSAL, REPLY_TO, DESTINATION, SENDER, SIGNATURE = range(1, 9)
KINDS = {PATH: "o", INTERFACE: "s", MEMBER: "s", REFUSAL: "s", REPLY_TO: "u", DESTINATION: "s", SENDER: "s", SIGNATURE: "g"}
NUMBERS = {"y": "B", "b": "I", "n": "h", "q": "H", "i": "i", "u": "I", "x": "q", "t": "Q", "d": "d"}


class Refused(Exception):
    """The other program said no, or is gone."""


def padded(data, size):
    return data + bytes(-len(data) % size)


def first_kind(kinds):
    """The first whole type of a signature: `a(so)i` starts with `a(so)`."""
    if kinds[0] == "a":
        return "a" + first_kind(kinds[1:])
    depth = 0
    for at, sign in enumerate(kinds):
        depth += (sign in "({") - (sign in ")}")
        if depth == 0:
            return kinds[:at + 1]


def each_kind(kinds):
    while kinds:
        kind = first_kind(kinds)
        yield kind
        kinds = kinds[len(kind):]


def room(kind):
    """The places where a value of this type can start: each so many bytes."""
    return {"(": 8, "{": 8, "a": 4, "s": 4, "o": 4, "g": 1, "v": 1}.get(kind[0]) or struct.calcsize(NUMBERS[kind[0]])


def put(data, kind, value):
    """Writes a value after what is there. A variant is a pair: its type and its value."""
    data = padded(data, room(kind))
    if kind in NUMBERS:
        return data + struct.pack("<" + NUMBERS[kind], value)
    if kind == "g":
        return data + bytes([len(value)]) + value.encode() + b"\0"
    if kind == "v":
        return put(put(data, "g", value[0]), value[0], value[1])
    if kind[0] in "({":
        for one, part in zip(each_kind(kind[1:-1]), value):
            data = put(data, one, part)
        return data
    if kind[0] == "a":
        length_at = len(data)
        data = start = padded(data + bytes(4), room(kind[1:]))
        for item in value:
            data = put(data, kind[1:], item)
        return data[:length_at] + struct.pack("<I", len(data) - len(start)) + data[length_at + 4:]
    return put(data, "u", len(value.encode())) + value.encode() + b"\0"


def take(data, at, kind):
    """The value at this place, and the place after it."""
    at += -at % room(kind)
    if kind in NUMBERS:
        return struct.unpack_from("<" + NUMBERS[kind], data, at)[0], at + room(kind)
    if kind == "v":
        kind, at = take(data, at, "g")
        return take(data, at, kind)
    if kind[0] in "({":
        parts = []
        for one in each_kind(kind[1:-1]):
            part, at = take(data, at, one)
            parts.append(part)
        return tuple(parts), at
    if kind[0] == "a":
        length, at = take(data, at, "u")
        at += -at % room(kind[1:])
        end, items = at + length, []
        while at < end:
            item, at = take(data, at, kind[1:])
            items.append(item)
        return items, at
    length, at = (data[at], at + 1) if kind == "g" else take(data, at, "u")
    return data[at:at + length].decode(), at + length + 1


class Message:
    def __init__(self, purpose, serial, fields, body):
        self.purpose, self.serial, self.fields, self.body = purpose, serial, fields, body
        self.member, self.sender, self.path = (fields.get(field, "") for field in (MEMBER, SENDER, PATH))


class Bus:
    """The bus that listens on a socket, with a name for this program when it has one."""

    def __init__(self, path, *names):
        self.socket = socket.socket(socket.AF_UNIX)
        self.socket.connect(path)
        self.socket.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
        assert self.socket.recv(200).startswith(b"OK")
        self.socket.sendall(b"BEGIN\r\n")
        self.serial, self.waiting = 0, []
        self.ask_bus("Hello")
        for name in names:
            self.ask_bus("RequestName", "su", name, 4)

    def send(self, purpose, fields, kinds="", *body):
        """Sends a message whose content has the types `kinds`. It gives its number."""
        content = b""
        for kind, value in zip(each_kind(kinds), body):
            content = put(content, kind, value)
        if kinds:
            fields = {**fields, SIGNATURE: kinds}
        self.serial += 1
        listed = b""
        for field, value in fields.items():
            listed = put(put(padded(listed, 8) + bytes([field]), "g", KINDS[field]), KINDS[field], value)
        head = struct.pack("<4sIII", b"l" + bytes([purpose, 0, 1]), len(content), self.serial, len(listed)) + listed
        self.socket.sendall(padded(head, 8) + content)
        return self.serial

    def read(self, size):
        data = b""
        while len(data) < size:
            more = self.socket.recv(size - len(data))
            if not more:
                raise SystemExit
            data += more
        return data

    def next(self):
        start = self.read(16)
        content, serial, length = struct.unpack("<III", start[4:])
        data, at, fields = self.read(length + -length % 8 + content), 0, {}
        while at < length:
            at += -at % 8
            fields[data[at]], at = take(data, at + 1, "v")
        body, rest, at = [], data[length + -length % 8:], 0
        for kind in each_kind(fields.get(SIGNATURE, "")):
            value, at = take(rest, at, kind)
            body.append(value)
        return Message(start[1], serial, fields, body)

    def receive(self):
        """The next message, one that came while an answer was awaited first."""
        return self.waiting.pop(0) if self.waiting else self.next()

    def ask(self, to, path, interface, member, kinds="", *body):
        """The answer to a call."""
        number = self.send(CALL, {PATH: path, INTERFACE: interface, MEMBER: member, DESTINATION: to}, kinds, *body)
        while True:
            message = self.next()
            if message.fields.get(REPLY_TO) != number:
                self.waiting.append(message)
            elif message.purpose == ERROR:
                raise Refused(message.fields[REFUSAL])
            else:
                return message.body

    def ask_bus(self, member, kinds="", *body):
        return self.ask("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", member, kinds, *body)

    def answer(self, call, kinds="", *body):
        self.send(RETURN, {REPLY_TO: call.serial, DESTINATION: call.sender}, kinds, *body)

    def refuse(self, call):
        self.send(ERROR, {REPLY_TO: call.serial, DESTINATION: call.sender, REFUSAL: "org.freedesktop.DBus.Error.UnknownMethod"})
