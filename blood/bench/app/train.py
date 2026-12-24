#!/usr/bin/env python3
"""Uses Focus for two minutes, so that a build that counts what runs (`blood build --pgo=generate=DIR`) has something
to count. The notes are those of fixtures/demo-vault, not the ones that run.py measures with.

    train.py PROGRAM VAULT

It works on a copy of VAULT and needs what `run.py measure` needs."""
import os, shutil, sys, tempfile
import run

SHIFT = ("-M", "ctrl", "-M", "shift")
FREE = ("-m", "shift", "-m", "ctrl")


def ctrl(key):
    return ("-M", "ctrl", "-k", key, "-m", "ctrl")


def command(s, name):
    s.keys(*SHIFT, "-k", "p", *FREE, "-s", "400", "-d", "40", name, "-s", "400", "-k", "Return", "-s", "700")


def turned(times):
    """The wheel over the page, down and up again."""
    return "move 420 300\nwait 200\n" + "wheel 0 1\nwait 30\n" * times + "wheel 0 -1\nwait 30\n" * times + "wait 300\n"


def use(s):
    s.point("move 420 240\nwait 200\nclick left\nwait 300\n")
    run.open_note(s, "Engagement lifecycle")
    s.point(turned(12) + "fingers 0 30\n" * 10 + "lift\nwait 900\n" + "fingers 0 -30\n" * 10 + "lift\nwait 900\nmove 420 240\nclick left\nwait 200\n")
    s.keys("-k", "End", "-k", "Return", "-d", "60", "The scope decides what is tested, and who is told.", "-k", "Return",
           "* a list item with **bold** and `code`", "-k", "Return", "-k", "BackSpace", "-s", "1500", *ctrl("z"), *ctrl("z"), "-s", "300")
    s.keys(*ctrl("b"), "-d", "60", "strong", *ctrl("b"), " /", "-s", "400", "-k", "Escape", "-k", "BackSpace", "-s", "300")
    run.open_note(s, "Tables")
    s.point(turned(12))
    run.open_note(s, "Code samples")
    s.point(turned(16) + "move 420 240\nclick left\nwait 200\n")
    s.keys("-d", "60", "let mut total = 0;", "-k", "Return", "// the sum of the rows", "-s", "1500")
    s.keys(*ctrl("e"), "-s", "500")
    s.point(turned(12))
    s.keys(*ctrl("e"), "-s", "300", *ctrl("f"), "-s", "300", "-d", "60", "the", "-k", "Return", "-k", "Return", "-s", "300", "-k", "Escape", "-s", "300")
    s.keys(*SHIFT, "-k", "f", *FREE, "-s", "500", "-d", "80", "report", "-s", "900")
    s.point("move 60 300\nwait 200\n" + "wheel 0 1\nwait 30\n" * 6 + "wait 300\n")
    for name in ("show the tags", "links of the note", "show what is known", "show the outline", "show the tasks", "show the calendar", "show files"):
        command(s, name)
    s.keys(*ctrl("k"), "-s", "400", "-d", "60", "rep", "-s", "400", "-k", "Down", "-k", "Down", "-k", "Escape", "-s", "300")
    s.keys(*ctrl("comma"), "-s", "900", "-k", "Escape", "-s", "300")
    s.keys(*ctrl("Tab"), "-s", "300", *ctrl("Tab"), "-s", "300", *ctrl("g"), "-s", "2500", "-k", "Escape", "-s", "500")
    s.rest(2)


def main(args):
    if len(args) != 2:
        sys.exit(__doc__)
    base = tempfile.mkdtemp(prefix="train-app-", dir=os.environ.get("TMPDIR"))
    try:
        vault = shutil.copytree(args[1], f"{base}/vault")
        session, _ = run.opened(args[0], vault, base, 4)
        use(session)
        session.close()
        print(f"{len(session.pressed)} keys, {len(session.turned)} turns of the wheel, {len(session.frames)} frames")
        session.discard()
    finally:
        shutil.rmtree(base, ignore_errors=True)


if __name__ == "__main__":
    main(sys.argv[1:])
