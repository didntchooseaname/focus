"""films.py FOLDER: writes film.gif and film.webp, eight images of 240 by 120 where a square goes from the left to the right."""
import struct, sys

WIDE, HIGH, SIDE, STEPS, PAUSE = 240, 120, 24, 8, 100


def blocks(data):
    return b"".join(bytes([len(data[i:i + 255])]) + data[i:i + 255] for i in range(0, len(data), 255)) + b"\0"


def gif():
    out = b"GIF89a" + struct.pack("<HHBBB", WIDE, HIGH, 0x91, 0, 0) + bytes.fromhex("1e1b4b f59e0b 000000 ffffff")
    out += b"\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0"
    for step in range(STEPS):
        left = step * (WIDE - SIDE) // (STEPS - 1)
        pixels = bytes(int(left <= x < left + SIDE and 48 <= y < 48 + SIDE) for y in range(HIGH) for x in range(WIDE))
        codes = b"".join(b"\x80" + pixels[i:i + 100] for i in range(0, len(pixels), 100)) + b"\x81"
        out += b"\x21\xf9\x04\0" + struct.pack("<H", PAUSE // 10) + b"\0\0\x2c" + struct.pack("<HHHHB", 0, 0, WIDE, HIGH, 0) + b"\x07" + blocks(codes)
    return out + b"\x3b"


def one_color(wide, high, color):
    bits, count = 0, 0
    red, green, blue = color
    parts = [(wide - 1, 14), (high - 1, 14), (0, 1), (0, 3), (0, 3)]
    parts += [part for value in (green, red, blue, 255) for part in ((1, 1), (0, 1), (1, 1), (value, 8))] + [(1, 1), (0, 1), (0, 1), (0, 1)]
    for value, size in parts:
        bits, count = bits | value << count, count + size
    data = b"\x2f" + bits.to_bytes((count + 7) // 8 + 2, "little")
    return chunk(b"VP8L", data)


def chunk(name, data):
    return name + struct.pack("<I", len(data)) + data + bytes(len(data) % 2)


def u24(value):
    return struct.pack("<I", value)[:3]


def webp():
    out = chunk(b"VP8X", b"\x02\0\0\0" + u24(WIDE - 1) + u24(HIGH - 1)) + chunk(b"ANIM", bytes(6))
    out += chunk(b"ANMF", u24(0) + u24(0) + u24(WIDE - 1) + u24(HIGH - 1) + u24(0) + b"\x02" + one_color(WIDE, HIGH, (6, 78, 59)))
    for step in range(STEPS):
        out += chunk(b"ANMF", u24(step * SIDE // 2) + u24(24) + u24(SIDE - 1) + u24(SIDE - 1) + u24(PAUSE) + b"\x02" + one_color(SIDE, SIDE, (253, 224, 71)))
    return b"RIFF" + struct.pack("<I", len(out) + 4) + b"WEBP" + out


for name, data in (("film.gif", gif()), ("film.webp", webp())):
    with open(f"{sys.argv[1]}/{name}", "wb") as file:
        file.write(data)
