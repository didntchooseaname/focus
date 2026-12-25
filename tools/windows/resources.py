#!/usr/bin/env python3
"""Puts the resources of a program in place of those of Blood, which keeps its manifest: resources.py BLOOD.res OURS.res"""
import struct
import sys

ICON, GROUP_ICON, VERSION = 3, 14, 16


def entries(data):
    at = 0
    while at < len(data):
        size, head = struct.unpack_from("<II", data, at)
        end = at + (head + size + 3 & ~3)
        marker, kind = struct.unpack_from("<HH", data, at + 8)
        yield kind if marker == 0xFFFF else None, data[at:end].ljust(end - at, b"\0")
        at = end


def main():
    kept, ours = sys.argv[1:]
    with open(kept, "rb") as file:
        out = [entry for kind, entry in entries(file.read()) if kind not in (ICON, GROUP_ICON, VERSION)]
    with open(ours, "rb") as file:
        out += [entry for kind, entry in entries(file.read()) if kind != 0]
    with open(kept, "wb") as file:
        file.write(b"".join(out))


main()
