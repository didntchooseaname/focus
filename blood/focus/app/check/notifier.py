"""notifier.py SOCKET SHOWN_FILE: the notices of a desktop on the bus of SOCKET.

It writes a line in SHOWN_FILE for each notice that it gets, and for each that is taken away. A SIGUSR1 presses the last one."""
import signal, sys
from bus import CALL, INTERFACE, MEMBER, PATH, SIGNAL, Bus

NAME = "org.freedesktop.Notifications"
bus, shown_file = sys.argv[1:3]
last = 0


def write(line):
    with open(shown_file, "a") as file:
        print(line, file=file)


def tell(member, kinds, *body):
    desktop.send(SIGNAL, {PATH: "/org/freedesktop/Notifications", INTERFACE: NAME, MEMBER: member}, kinds, *body)


def press(*_):
    tell("ActivationToken", "us", last, "made-up")
    tell("ActionInvoked", "us", last, "default")
    tell("NotificationClosed", "uu", last, 2)


desktop = Bus(bus, NAME)
signal.signal(signal.SIGUSR1, press)
while True:
    message = desktop.receive()
    if message.purpose != CALL:
        continue
    if message.member == "GetCapabilities":
        desktop.answer(message, "as", ["body", "actions", "body-markup"])
    elif message.member == "Notify":
        last += 1
        write(f"shown {last}: {message.body[3]}|{message.body[4]}")
        desktop.answer(message, "u", last)
    elif message.member == "CloseNotification":
        write(f"closed {message.body[0]}")
        desktop.answer(message)
    else:
        desktop.refuse(message)
