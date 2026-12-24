"""composer.py ORDERS SAID: an input method for the checks, in the compositor of WAYLAND_DISPLAY.

It reads its orders in the pipe ORDERS, a line for each, and writes in the file SAID what it hears of the window:

compose TEXT       shows TEXT at the caret, as a word that is still being chosen
choose TEXT        gives TEXT to the window, in place of what was composed
follow TEXT/NEXT   gives TEXT and composes NEXT at once, as the methods for Korean do
clear              composes nothing any more
leave              says only that it is done, which gives up what was composed too

A window of candidates, of one color, stands where the compositor puts it: `composer.py where` reads a picture of grim
(`-t ppm`) and prints the place of its corner, or nothing."""
import os, select, socket, struct, sys

WIDTH, HEIGHT = 60, 12
COLOR = (255, 0, 255)
DISPLAY = 1


def where(data):
    _, size, _, points = data.split(b"\n", 3)
    width = int(size.split()[0])
    row = bytes(COLOR) * WIDTH
    at = points.find(row)
    if at >= 0:
        print(at // 3 % width, at // 3 // width)


class Wire:
    """The compositor: objects by their numbers, and what each hears."""

    def __init__(self):
        self.socket = socket.socket(socket.AF_UNIX)
        self.socket.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"]))
        self.last, self.heard, self.rest = DISPLAY, {}, b""

    def new(self, hears=None):
        self.last += 1
        self.heard[self.last] = hears or (lambda *_: None)
        return self.last

    def send(self, thing, order, *parts, files=()):
        body = b""
        for part in parts:
            if isinstance(part, str):
                text = part.encode() + b"\0"
                body += struct.pack("<I", len(text)) + text + bytes(-len(text) % 4)
            else:
                body += struct.pack("<I", part & 0xFFFFFFFF)
        head = struct.pack("<II", thing, (len(body) + 8) << 16 | order)
        socket.send_fds(self.socket, [head + body], files)

    def receive(self):
        more = self.socket.recv(65536)
        if not more:
            raise SystemExit
        self.rest += more
        while len(self.rest) >= 8:
            thing, head = struct.unpack_from("<II", self.rest)
            if len(self.rest) < head >> 16:
                return
            body, self.rest = self.rest[8:head >> 16], self.rest[head >> 16:]
            if thing == DISPLAY and head & 0xFFFF == 0:
                raise SystemExit(f"the compositor refuses: {body[12:]!r}")
            self.heard.get(thing, lambda *_: None)(head & 0xFFFF, body)

    def settle(self):
        """Waits until all that was sent was read."""
        done = []
        self.send(DISPLAY, 0, self.new(lambda *_: done.append(True)))
        while not done:
            self.receive()


def text_in(body):
    length = struct.unpack_from("<I", body)[0]
    return body[4:3 + length].decode()


def globals_of(wire):
    """What the compositor has, as a function that binds one by its name."""
    found, registry = {}, wire.new(lambda _, body: found.setdefault(text_in(body[4:]), struct.unpack_from("<I", body)[0]))
    wire.send(DISPLAY, 1, registry)
    wire.settle()

    def bind(name):
        thing = wire.new()
        wire.send(registry, 0, found[name], name, 1, thing)
        return thing

    return bind


class Composer:
    def __init__(self, said):
        self.said, self.turns = said, 0
        self.wire = Wire()
        seat, compositor, memory, manager = map(globals_of(self.wire), ("wl_seat", "wl_compositor", "wl_shm", "zwp_input_method_manager_v2"))
        self.method = self.wire.new(self.hear)
        self.wire.send(manager, 0, seat, self.method)
        self.show(compositor, memory)
        self.wire.settle()
        self.tell("ready")

    def show(self, compositor, memory):
        """The window of the candidates. The compositor shows it while the method composes for somebody."""
        surface, popup, pool, picture = self.wire.new(), self.wire.new(self.hear_place), self.wire.new(), self.wire.new()
        self.wire.send(compositor, 0, surface)
        self.wire.send(self.method, 4, popup, surface)
        size = WIDTH * HEIGHT * 4
        file = os.memfd_create("candidates")
        os.write(file, bytes((COLOR[2], COLOR[1], COLOR[0], 255)) * (WIDTH * HEIGHT))
        self.wire.send(memory, 0, pool, size, files=[file])
        self.wire.send(pool, 0, picture, 0, WIDTH, HEIGHT, WIDTH * 4, 0)
        self.wire.send(surface, 1, picture, 0, 0)
        self.wire.send(surface, 2, 0, 0, WIDTH, HEIGHT)
        self.wire.send(surface, 6)

    def tell(self, *words):
        print(*words, file=self.said, flush=True)

    def hear(self, event, body):
        if event in (0, 1):
            self.tell("on" if event == 0 else "off")
        elif event == 2:
            self.tell("around", repr(text_in(body)))
        elif event == 4:
            self.tell("kind", *struct.unpack("<II", body))
        elif event == 5:
            self.turns += 1
        elif event == 6:
            raise SystemExit("another input method is there")

    def hear_place(self, _, body):
        self.tell("caret", *struct.unpack("<iiii", body))

    def compose(self, text):
        size = len(text.encode())
        self.wire.send(self.method, 1, text, size, size)

    def follow(self, line):
        order, _, text = line.partition(" ")
        if order == "compose":
            self.compose(text)
        elif order == "choose":
            self.wire.send(self.method, 0, text)
        elif order == "follow":
            chosen, _, text = text.partition("/")
            self.wire.send(self.method, 0, chosen)
            self.compose(text)
        elif order == "clear":
            self.compose("")
        elif order != "leave":
            raise SystemExit(f"{order}: not known")
        self.wire.send(self.method, 3, self.turns)


def main():
    if sys.argv[1] == "where":
        return where(sys.stdin.buffer.read())
    orders, rest = os.open(sys.argv[1], os.O_RDWR), b""
    with open(sys.argv[2], "a") as said:
        composer = Composer(said)
        while True:
            ready, _, _ = select.select([composer.wire.socket, orders], [], [])
            if composer.wire.socket in ready:
                composer.wire.receive()
            if orders in ready:
                *lines, rest = (rest + os.read(orders, 65536)).split(b"\n")
                for line in lines:
                    composer.follow(line.decode())


if __name__ == "__main__":
    main()
