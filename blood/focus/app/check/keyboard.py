"""keyboard.py LAYOUT: a keyboard of that layout, in the compositor of WAYLAND_DISPLAY. It presses the keys that each line
of its input names, and says a line once they are pressed.

wtype makes a layout of its own, where a key writes one thing. This one has the layout of a person, with its accents
that wait for a letter. A line is what is on the keys: "^e" is the accent, then the letter. A key that writes nothing is
by its name: "{Escape}", "{ctrl+k}". The key of the menus is the Compose key, as those who want one often set it."""
import os, sys, time

from composer import Wire, globals_of

ROWS = ([41, *range(2, 14)], range(16, 28), [*range(30, 41), 43], [86, *range(44, 54)])
LAYOUTS = {
    "fr": ("²&é\"'(-è_çà)=", "azertyuiop^$", "qsdfghjklmù*", "<wxcvbn,;:!"),
    "fr(bepo)": ("$\"«»()@+-/*=%", "bépoè^vdljzw", "auie,ctsrnmç", "êàyx.k'qghf"),
    "us(intl)": ("`1234567890-=", "qwertyuiop[]", "asdfghjkl;'\\", "<zxcvbnm,./"),
}
SHIFT, CTRL, ALTGR = 42, 29, 100
HELD = {SHIFT: 1, CTRL: 4, ALTGR: 128}
WITH = {"fr": {"¨": (SHIFT, "^")}, "fr(bepo)": {"¨": (ALTGR, "i")}, "us(intl)": {"^": (SHIFT, "6"), "¨": (SHIFT, "'")}}
NAMED = {"Escape": 1, "BackSpace": 14, "Return": 28, "End": 107, "F12": 88, "Compose": 127}


def presses(layout, text):
    """The keys to press, each with those to hold."""
    places = {" ": 57}
    for row, written in zip(ROWS, LAYOUTS[layout]):
        places.update(zip(written, row))
    while text:
        if text[0] == "{":
            name, _, text = text[1:].partition("}")
            *held, key = name.split("+")
            yield [{"ctrl": CTRL, "shift": SHIFT}[one] for one in held], NAMED.get(key) or places[key]
            continue
        one, text = text[0], text[1:]
        held, one = WITH[layout].get(one, (None, one))
        if one not in places and one.lower() in places:
            held, one = SHIFT, one.lower()
        yield [held] if held else [], places[one]


def main():
    layout = sys.argv[1]
    wire = Wire()
    bind = globals_of(wire)
    seat, maker = bind("wl_seat"), bind("zwp_virtual_keyboard_manager_v1")
    keyboard = wire.new()
    wire.send(maker, 0, seat, keyboard)
    keymap = (
        'xkb_keymap { xkb_keycodes { include "evdev+aliases(qwerty)" }; xkb_types { include "complete" };'
        f' xkb_compat {{ include "complete" }}; xkb_symbols {{ include "pc+{layout}+inet(evdev)+compose(menu)" }}; }};'
    ).encode() + b"\0"
    file = os.memfd_create("keymap")
    os.write(file, keymap)
    wire.send(keyboard, 0, 1, len(keymap), files=[file])
    wire.settle()
    time.sleep(0.6)

    down = {}

    def turn(place, is_down):
        wire.send(keyboard, 1, time.monotonic_ns() // 1000000, place, is_down)
        if place in HELD:
            down[place] = is_down
            wire.send(keyboard, 2, sum(HELD[key] for key, is_held in down.items() if is_held), 0, 0, 0)

    for line in sys.stdin:
        for held, place in presses(layout, line.rstrip("\n")):
            order = [*held, place]
            for key in order:
                turn(key, 1)
            for key in reversed(order):
                turn(key, 0)
            wire.settle()
            time.sleep(0.03)
        print("pressed", flush=True)


if __name__ == "__main__":
    main()
