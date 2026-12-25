#!/usr/bin/env python3
"""Writes a Windows icon that holds PNG pictures: icon.py OUT.ico PNG..."""
import struct
import sys


def main():
    out, *pictures = sys.argv[1:]
    held = [open(name, "rb").read() for name in pictures]
    at = 6 + 16 * len(held)
    head = struct.pack("<HHH", 0, 1, len(held))
    for data in held:
        width, height = struct.unpack(">II", data[16:24])
        head += struct.pack("<BBBBHHII", width % 256, height % 256, 0, 0, 1, 32, len(data), at)
        at += len(data)
    with open(out, "wb") as file:
        file.write(head + b"".join(held))


main()
