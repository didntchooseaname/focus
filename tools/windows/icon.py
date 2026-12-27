#!/usr/bin/env python3
"""Draws the icon of the Windows programs again, to run in `nix develop .#windows` when the picture changes:
icon.py assets/icons/focus.svg blood/focus/app/focus.ico blood/focus/mcp/focus.ico"""
import struct
import subprocess
import sys

SIZES = (16, 20, 24, 32, 40, 48, 64, 256)


def main():
    picture, *icons = sys.argv[1:]
    drawn = [
        subprocess.run(["rsvg-convert", "--width", str(size), "--height", str(size), picture], check=True, capture_output=True).stdout
        for size in SIZES
    ]
    at = 6 + 16 * len(drawn)
    head = struct.pack("<HHH", 0, 1, len(drawn))
    for size, data in zip(SIZES, drawn):
        head += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), at)
        at += len(data)
    for icon in icons:
        with open(icon, "wb") as file:
            file.write(head + b"".join(drawn))


main()
