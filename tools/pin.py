#!/usr/bin/env python3
"""Says where the packages of Blood that Focus does not copy come from.

  tools/pin.py COMMIT     from that commit of Blood, its whole name: for corrections that no release has yet
  tools/pin.py release    from the tag of the compiler

Every package.blood is written again. Then: cd blood && blood pkg lock, and the new hash in nix/package.nix.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
URL = "https://github.com/anomalyco/blood.git"
SOURCE = re.compile(r'name: "([\w.]+)", source: (?:\.Blood|\.Git \{ url: "%s", rev: "\w+", path: "[^"]+" \})' % re.escape(URL))


def written(name, commit):
    if commit == "release":
        return f'name: "{name}", source: .Blood'
    return f'name: "{name}", source: .Git {{ url: "{URL}", rev: "{commit}", path: "pkg/{name.replace(".", "/")}" }}'


def main():
    if len(sys.argv) != 2 or not re.fullmatch(r"release|[0-9a-f]{40}", sys.argv[1]):
        sys.exit(__doc__)
    for manifest in sorted((ROOT / "blood").rglob("package.blood")):
        before = manifest.read_text()
        after = SOURCE.sub(lambda found: written(found.group(1), sys.argv[1]), before)
        if after != before:
            manifest.write_text(after)


if __name__ == "__main__":
    main()
