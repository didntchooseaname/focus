import os, select, socket, sys

from bus import CALL, INTERFACE, MEMBER, PATH, REPLY_TO, RETURN, SIGNAL, Bus

CONTEXT, FACE = "/org/freedesktop/IBus/InputContext_1", "org.freedesktop.IBus.InputContext"


def words(text):
    looks = ("(sa{sv}av)", ("IBusAttrList", [], []))
    return ("(sa{sv}sv)", ("IBusText", [], text, looks))


class Window(Bus):
    def __init__(self, connection):
        self.socket, self.serial, self.waiting = connection, 0, []
        assert self.read(1) == b"\0"
        while (line := self.line()) != b"BEGIN":
            connection.sendall(b"AGREE_UNIX_FD\r\n" if line.startswith(b"NEGOTIATE") else b"OK 0123456789abcdef0123456789abcdef\r\n")

    def line(self):
        data = b""
        while not data.endswith(b"\r\n"):
            data += self.read(1)
        return data[:-2]

    def answer(self, call, kinds="", *body):
        self.send(RETURN, {REPLY_TO: call.serial}, kinds, *body)

    def signal(self, member, kinds="", *body):
        self.send(SIGNAL, {PATH: CONTEXT, INTERFACE: FACE, MEMBER: member}, kinds, *body)


class Method:
    def __init__(self, path, said):
        self.said, self.window, self.silent = said, None, False
        self.door = socket.socket(socket.AF_UNIX)
        self.door.bind(path)
        self.door.listen(8)
        self.tell("ready")

    def tell(self, *parts):
        print(*parts, file=self.said, flush=True)

    def meet(self):
        connection, _ = self.door.accept()
        try:
            window = Window(connection)
        except SystemExit:
            return
        self.window = window

    def hear(self):
        call = self.window.next()
        if call.purpose != CALL:
            return
        name, answer = call.member, ()
        if name == "Hello":
            answer = "s", ":1.1"
        elif name == "CreateInputContext":
            answer = "o", CONTEXT
        elif name == "ProcessKeyEvent":
            answer = "b", False
        elif name == "SetCursorLocation":
            self.tell("caret", *call.body)
        elif name == "Set":
            self.tell("kind", *call.body[2])
        elif name in ("FocusIn", "FocusOut", "Reset"):
            self.tell(name)
        if answer:
            self.window.answer(call, *answer)

    def compose(self, text):
        self.window.signal("UpdatePreeditText", "vub", words(text), len(text), bool(text))

    def follow(self, line):
        order, _, text = line.partition(" ")
        if order == "compose":
            self.compose(text)
        elif order == "choose":
            self.compose("")
            self.window.signal("CommitText", "v", words(text))
        elif order == "follow":
            chosen, _, text = text.partition("/")
            self.window.signal("CommitText", "v", words(chosen))
            self.compose(text)
        elif order in ("clear", "leave"):
            self.window.signal("HidePreeditText")
        elif order in ("silent", "speak"):
            self.silent = order == "silent"
        else:
            raise SystemExit(f"{order}: not known")


def main():
    orders, rest = os.open(sys.argv[1], os.O_RDWR), b""
    with open(sys.argv[2], "a") as said:
        method = Method(sys.argv[3], said)
        while True:
            heard = [orders, method.door]
            if method.window and not method.silent:
                heard.append(method.window.socket)
            ready, _, _ = select.select(heard, [], [])
            if method.window and method.window.socket in ready:
                try:
                    method.hear()
                except SystemExit:
                    method.window = None
                    method.tell("gone")
            if method.door in ready:
                method.meet()
            if orders in ready:
                *lines, rest = (rest + os.read(orders, 65536)).split(b"\n")
                for line in lines:
                    method.follow(line.decode())


if __name__ == "__main__":
    main()
