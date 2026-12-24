#!/usr/bin/env python3
"""Releases of a server that is not that of Focus, signed by a key that everybody knows. For update.sh.

  releases.py key                          the key of these releases, as focus/update/signature.blood writes one
  releases.py publish DIR VERSION FILE..   puts the files of a version in DIR, which is its latest
  releases.py serve DIR PORT               serves DIR on this machine, until it is stopped
"""
import base64
import functools
import hashlib
import http.server
import pathlib
import shutil
import sys

P = 2**255 - 19
ORDER = 2**252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, P - 2, P) % P
SEED = bytes(range(32))
KEY_ID = bytes(range(1, 9))


def add(a, b):
    e = (a[1] - a[0]) * (b[1] - b[0]) % P
    f = (a[1] + a[0]) * (b[1] + b[0]) % P
    g = 2 * a[3] * b[3] * D % P
    h = 2 * a[2] * b[2] % P
    x, y, z, t = f - e, h - g, h + g, f + e
    return (x * y % P, z * t % P, y * z % P, x * t % P)


def times(n, point):
    out = (0, 1, 1, 0)
    while n:
        if n & 1:
            out = add(out, point)
        point = add(point, point)
        n >>= 1
    return out


def base_point():
    y = 4 * pow(5, P - 2, P) % P
    square = (y * y - 1) * pow(D * y * y + 1, P - 2, P) % P
    x = pow(square, (P + 3) // 8, P)
    if (x * x - square) % P:
        x = x * pow(2, (P - 1) // 4, P) % P
    if x & 1:
        x = P - x
    return (x, y, 1, x * y % P)


def packed(point):
    inverse = pow(point[2], P - 2, P)
    x, y = point[0] * inverse % P, point[1] * inverse % P
    return (y | (x & 1) << 255).to_bytes(32, "little")


def number(data):
    return int.from_bytes(hashlib.sha512(data).digest(), "little") % ORDER


def secret():
    whole = hashlib.sha512(SEED).digest()
    scalar = int.from_bytes(whole[:32], "little") & (1 << 254) - 8 | 1 << 254
    return scalar, whole[32:]


def public():
    return packed(times(secret()[0], base_point()))


def sign(message):
    scalar, prefix = secret()
    once = number(prefix + message)
    first = packed(times(once, base_point()))
    return first + ((once + number(first + public() + message) * scalar) % ORDER).to_bytes(32, "little")


def minisign(text):
    comment = "timestamp:1700000000\tfile:SHA256SUMS.txt"
    own = sign(hashlib.blake2b(text).digest())
    first = base64.b64encode(b"ED" + KEY_ID + own).decode()
    second = base64.b64encode(sign(own + comment.encode())).decode()
    return f"untrusted comment: signature of a trial\n{first}\ntrusted comment: {comment}\n{second}\n"


def publish(folder, version, *files):
    of_version = pathlib.Path(folder, "download", f"v{version}")
    latest = pathlib.Path(folder, "latest", "download")
    for place in (of_version, latest):
        place.mkdir(parents=True, exist_ok=True)
    lines = []
    for file in sorted(files, key=lambda name: pathlib.Path(name).name):
        name = pathlib.Path(file).name
        shutil.copyfile(file, of_version / name)
        lines.append(f"{hashlib.sha256((of_version / name).read_bytes()).hexdigest()}  {name}\n")
    text = "".join(lines)
    for place in (of_version, latest):
        (place / "SHA256SUMS.txt").write_text(text)
        (place / "SHA256SUMS.txt.minisig").write_text(minisign(text.encode()))


def key():
    def row(data):
        return ", ".join(f"0x{byte:02X}" for byte in data)

    point = public()
    print("pub const RELEASE_KEY: ReleaseKey = ReleaseKey {")
    print(f"    id: [{row(KEY_ID)}]")
    print("    point: [")
    print(f"        {row(point[:16])}")
    print(f"        {row(point[16:])}")
    print("    ]")
    print("}")


def serve(folder, port):
    handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=folder)
    http.server.ThreadingHTTPServer(("127.0.0.1", int(port)), handler).serve_forever()


if __name__ == "__main__":
    {"key": key, "publish": publish, "serve": serve}[sys.argv[1]](*sys.argv[2:])
