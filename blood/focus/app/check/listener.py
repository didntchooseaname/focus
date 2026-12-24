"""listener.py SOCKET WHAT..: a screen reader for the checks, on the bus of SOCKET. WHAT is one of:

listen            stands for the service and the registry of AT-SPI, and prints what the window says, a line for each event
tree              prints the window: roles, names, states and texts
press ROLE WORDS  does what a press does on the first thing that has this role, and this name or this text
put NAME PLACE    puts the caret before this letter of the first text that has these words
write TEXT PLACE  writes in the field that has the keyboard, before this letter
turn N            presses the tab N of the window, from 1, and prints its name; it fails when there is none
crowd             prints each two things to press that cover one another, and each that is not whole in the window

A program that listens has to run for the others to find the window."""
import sys
from bus import CALL, INTERFACE, MEMBER, PATH, SIGNAL, Bus, Refused

LAUNCHER, REGISTRY = "org.a11y.Bus", "org.a11y.atspi.Registry"
FAMILY, ROOT = "org.a11y.atspi.", "/org/a11y/atspi/accessible/root"
PROPERTIES = "org.freedesktop.DBus.Properties"
LETTER, WORD, LINE = 0, 1, 3
IN_USE = 8
STATES = {1: "active", 4: "checked", 5: "collapsed", 10: "expanded", 12: "focused", 16: "modal", 20: "pressed", 23: "selected"}
SILENT = ("ChildrenChanged",)
PRESSED = ("page tab", "button", "toggle button", "radio button", "check box", "entry", "combo box")


class Thing:
    """An object of the window, as a reader asks for it."""

    def __init__(self, bus, link):
        self.bus, (self.program, self.path) = bus, link

    def ask(self, family, member, kinds="", *body):
        return self.bus.ask(self.program, self.path, FAMILY + family, member, kinds, *body)

    def has(self, family, name):
        return self.bus.ask(self.program, self.path, PROPERTIES, "Get", "ss", FAMILY + family, name)[0]

    def role(self):
        return self.ask("Accessible", "GetRoleName")[0]

    def name(self):
        return self.has("Accessible", "Name")

    def kids(self):
        return [Thing(self.bus, link) for link in self.ask("Accessible", "GetChildren")[0]]

    def states(self):
        low, high = self.ask("Accessible", "GetState")[0]
        bits = low | high << 32
        return [word for number, word in STATES.items() if bits >> number & 1] + ([] if bits >> IN_USE & 1 else ["not in use"])

    def is_text(self):
        return FAMILY + "Text" in self.ask("Accessible", "GetInterfaces")[0]

    def text(self):
        return self.ask("Text", "GetText", "ii", 0, -1)[0] if self.is_text() else None

    def around(self, place, unit):
        return self.ask("Text", "GetStringAtOffset", "iu", place, unit)[0]

    def said(self):
        try:
            return f"{self.role()} {self.name()!r}"
        except Refused:
            return "what is gone"


def window(bus):
    """The window of the first program that said that it is there."""
    programs = bus.ask(REGISTRY, ROOT, FAMILY + "Accessible", "GetChildren")[0]
    return Thing(bus, programs[0]).kids()[0]


def everything(thing, depth=0):
    yield thing, depth
    for kid in thing.kids():
        yield from everything(kid, depth + 1)


def show(thing, depth):
    line = "  " * depth + thing.said()
    marks = thing.states()
    known = dict(thing.ask("Accessible", "GetAttributes")[0])
    if "level" in known:
        marks.append("level " + known["level"])
    if "posinset" in known:
        marks.append(f"{known['posinset']} of {known['setsize']}")
    if marks:
        line += f" [{', '.join(marks)}]"
    text = thing.text()
    if text is not None:
        line += f" {text!r}"
    print(line)


def place(thing):
    """Where it is in the window: its edges from the left, the top, the right and the bottom."""
    x, y, w, h = thing.ask("Component", "GetExtents", "u", 1)[0]
    return x, y, x + w, y + h


def crowd(top):
    """What of the window a reader could not press, or would press for another thing. Rows can be out of sight."""
    _, _, right, bottom = place(top)
    for holder, _ in everything(top):
        pressed = [(kid, place(kid)) for kid in holder.kids() if kid.role() in PRESSED]
        for at, (one, (x, y, x2, y2)) in enumerate(pressed):
            if x2 > x and (x < 0 or x2 > right + 1 or (one.role() == "page tab" and y2 > bottom + 1)):
                yield f"{one.said()} is out of the window: {x} to {x2} of {right}"
            for other, (ox, oy, ox2, oy2) in pressed[at + 1:]:
                if min(x2, ox2) - max(x, ox) > 1 and min(y2, oy2) - max(y, oy) > 1:
                    yield f"{one.said()} covers {other.said()}"


def tell(bus, message):
    """A line for an event, with what a reader asks for when it hears it."""
    thing = Thing(bus, (message.sender, message.path))
    detail, first, _, what = message.body[:4]
    line = f"{message.member}{':' if detail else ''}{detail} {first} <- {thing.said()}"
    try:
        if isinstance(what, tuple):
            line += " -> " + Thing(bus, what).said()
        elif isinstance(what, str):
            line += f" {what!r}"
        if message.member == "TextCaretMoved":
            line += f" letter {thing.around(first, LETTER)!r} word {thing.around(first, WORD)!r} line {thing.around(first, LINE)!r}"
    except Refused:
        line += " what is gone"
    print(line, flush=True)


def listen(path):
    bus = Bus(path, REGISTRY, LAUNCHER)
    bus.ask_bus("AddMatch", "s", "type='signal'")
    program = None
    while True:
        message = bus.receive()
        if message.purpose == SIGNAL and message.fields[INTERFACE].startswith(FAMILY + "Event."):
            if message.sender != REGISTRY and message.member not in SILENT:
                tell(bus, message)
        elif message.purpose != CALL:
            continue
        elif message.member == "GetAddress":
            bus.answer(message, "s", "unix:path=" + path)
        elif message.member == "Embed":
            program = message.body[0]
            bus.answer(message, "(so)", (REGISTRY, ROOT))
            print("a program is there", flush=True)
        elif message.member == "GetChildren":
            bus.answer(message, "a(so)", [program] if program else [])
        elif message.member == "GetRegisteredEvents":
            bus.answer(message, "a(ss)", [(":1.0", "Object:")])
        else:
            bus.refuse(message)


def main():
    path, what, *rest = sys.argv[1:]
    if what == "listen":
        return listen(path)
    top = window(Bus(path))
    if what == "tree":
        for thing, depth in everything(top):
            show(thing, depth)
    elif what == "press":
        role, words = rest
        next(thing for thing, _ in everything(top) if thing.role() == role and words in (thing.name(), thing.text())).ask("Action", "DoAction", "i", 0)
    elif what == "turn":
        tabs = [thing for thing, _ in everything(top) if thing.role() == "page tab"]
        if int(rest[0]) > len(tabs):
            sys.exit(1)
        tab = tabs[int(rest[0]) - 1]
        print(tab.name())
        tab.ask("Action", "DoAction", "i", 0)
    elif what == "crowd":
        for line in crowd(top):
            print(line)
    elif what == "put":
        words, place = rest
        next(thing for thing, _ in everything(top) if words in (thing.text() or "")).ask("Text", "SetCaretOffset", "i", int(place))
    elif what == "write":
        text, place = rest
        field = next(thing for thing, _ in everything(top) if thing.role() == "entry" and "focused" in thing.states())
        field.ask("EditableText", "InsertText", "isi", int(place), text, len(text))
    else:
        sys.exit(f"{what}: not known")


main()
