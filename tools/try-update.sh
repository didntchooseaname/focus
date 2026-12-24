#!/usr/bin/env bash
set -euo pipefail
unset DISPLAY WAYLAND_DISPLAY
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
pointer=$(realpath "${1:?usage: tools/try-update.sh POINTER [PICTURES]}") pictures=${2:-}
if [ -z "${WGPU_NATIVE_LIB:-}" ]; then
    mkdir -p "$root/target"
    exec nix develop "$root" --profile "$root/target/shell" --command "${BASH_SOURCE[0]}" "$pointer" $pictures
fi
work=$root/target/try-update sources=$root/target/try-update/sources
check=$root/blood/focus/app/check
export FOCUS_RELEASES=$work/releases FOCUS_RELEASES_PORT=28473
if [ -z "${FOCUS_TRIED:-}" ]; then
    rm -rf "$work"
    mkdir -p "$sources"
    git -C "$root" archive HEAD | tar -x -C "$sources"
    python3 -I - "$sources/blood/focus/update" "http://127.0.0.1:$FOCUS_RELEASES_PORT" "$(python3 -I "$check/releases.py" key)" <<'P'
import pathlib, re, sys

folder, address, key = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
for name, wanted, new in (
    ("signature.blood", r"(?s)pub const RELEASE_KEY: ReleaseKey = ReleaseKey \{.*?\n\}", key),
    ("release.blood", r'(?m)^priv const RELEASES: str = ".*"$', f'priv const RELEASES: str = "{address}"'),
):
    text, times = re.subn(wanted, lambda _: new, (folder / name).read_text())
    if times != 1:
        sys.exit(f"{name} is not as it was: this script has to follow it")
    (folder / name).write_text(text)
P
    first=$("$sources/tools/release.py" version)
    later=${first%.*}.$((${first##*.} + 1))
    for version in "$first" "$later"; do
        "$sources/tools/release.py" stamp "$version"
        "$sources/tools/build.sh" "$work/tree"
        "$sources/tools/package.sh" archive "$work/tree"
    done
    python3 -I "$check/releases.py" publish "$FOCUS_RELEASES" "$later" "$sources/dist/focus-$later-linux-x86_64.tar.gz"
    tar -x -C "$work" -f "$sources/dist/focus-$first-linux-x86_64.tar.gz"
    mv "$work/focus-$first-linux-x86_64" "$work/first"
fi
exec bash "$check/update.sh" "$work/first/bin/focus" "$pointer" ${pictures:+"$pictures"}
