"""portal.py SOCKET SCHEME_FILE ASKED_FILE [CHOSEN_FILE]: the settings of a desktop on the bus of SOCKET, and its window
where files are chosen.

It answers what the color scheme is with the number in SCHEME_FILE, writes a line in ASKED_FILE for each time that it
was asked, and says that the setting changed when it gets SIGUSR1. Who is asked for files chooses those of CHOSEN_FILE, one in each
line, and gives up when it is empty. SCHEME_FILE.motion has the number of the wish for less motion, when there is one."""
import pathlib, signal, sys
from bus import CALL, INTERFACE, MEMBER, PATH, SIGNAL, Bus

bus, scheme_file, asked_file = sys.argv[1:4]
chosen_file = sys.argv[4] if len(sys.argv) > 4 else None
motion_file = pathlib.Path(scheme_file + ".motion")


def scheme():
    with open(scheme_file) as file:
        return int(file.read())


def tell(*_):
    portal.send(SIGNAL, {PATH: "/org/freedesktop/portal/desktop", INTERFACE: "org.freedesktop.portal.Settings", MEMBER: "SettingChanged"},
                "ssv", "org.freedesktop.appearance", "color-scheme", ("u", scheme()))


def choose(message):
    request = "/org/freedesktop/portal/desktop/request/focus"
    portal.answer(message, "o", request)
    chosen = [pathlib.Path(line).as_uri() for line in pathlib.Path(chosen_file).read_text().splitlines()]
    portal.send(SIGNAL, {PATH: request, INTERFACE: "org.freedesktop.portal.Request", MEMBER: "Response"},
                "ua{sv}", 0 if chosen else 1, [("uris", ("as", chosen))])


portal = Bus(bus, "org.freedesktop.portal.Desktop")
signal.signal(signal.SIGUSR1, tell)
while True:
    message = portal.receive()
    if message.purpose == CALL:
        if message.member == "ReadOne" and message.body[1] != "color-scheme":
            if message.body[1] == "reduced-motion" and motion_file.exists():
                portal.answer(message, "v", ("u", int(motion_file.read_text())))
            else:
                portal.refuse(message)
        elif message.member == "ReadOne":
            with open(asked_file, "a") as file:
                print("asked", file=file)
            portal.answer(message, "v", ("u", scheme()))
        elif message.member == "OpenFile" and chosen_file:
            choose(message)
        else:
            portal.refuse(message)
