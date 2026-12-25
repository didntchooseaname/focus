#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
version=${1:-$("$root/tools/release.py" version)}
name=focus-$version-linux-x86_64
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export HOME=$work/home
mkdir -p "$HOME"
unset DISPLAY WAYLAND_DISPLAY DBUS_SESSION_BUS_ADDRESS XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME XDG_RUNTIME_DIR
unset FOCUS_ASSETS FOCUS_CONFIG_DIR FOCUS_DATA_DIR FOCUS_CACHE_DIR
failed=0
says() {
    local what=$1 expected=$2 said
    shift 2
    said=$(timeout 30 "$@" 2>&1) || true
    if [ "$said" = "$expected" ]; then echo "ok: $what"; else echo "FAILED: $what: $said"; failed=1; fi
}
tar -x -z -f "$root/dist/$name.tar.gz" -C "$work"
says "the archive has one folder" "$name" ls "$work" --ignore=home
says "the program of the archive starts" "$version" "$work/$name/bin/focus" --version
if [ $failed = 1 ]; then
    lacks=$(ldd "$work/$name/bin/focus" | sed -n 's/^\s*\(.*\) => not found$/\1/p' | paste -sd' ')
    [ -z "$lacks" ] || echo "        this machine lacks $lacks"
fi
says "the archive says its version" "$version" cat "$work/$name/share/focus/version"
says "the list of the archive has all its files" "" diff "$work/$name/share/focus/files" \
    <(cd "$work/$name" && find . -type f -printf '%P\n' | LC_ALL=C sort)
if timeout 30 "$work/$name/bin/focus-mcp" --version > /dev/null; then echo "ok: so does the one for the agents"; else echo "FAILED: focus-mcp"; failed=1; fi
mkdir -p "$HOME/.local/lib"
mv "$work/$name" "$HOME/.local/lib/focus"
home=$HOME/.local/lib/focus
if said=$(PATH=$HOME/.local/bin:$PATH "$home/install-desktop.sh" 2>&1); then echo "ok: the archive installs itself where a build from the sources goes"; else echo "FAILED: install-desktop.sh: $said"; failed=1; fi
says "the installed program starts" "$version" "$HOME/.local/bin/focus" --version
says "the menu starts the installed program" "TryExec=$home/bin/focus" grep ^TryExec= "$HOME/.local/share/applications/focus.desktop"
says "it leaves the menu" "Focus is out of the menu" "$home/install-desktop.sh" --remove
says "its folder stays" "$version" "$home/bin/focus" --version
image=$root/dist/Focus-$version-x86_64.AppImage
if [ -f "$image" ]; then
    chmod +x "$image"
    says "the image starts" "$version" "$image" --appimage-extract-and-run --version
    says "the image starts the server for the agents" "$("$home/bin/focus-mcp" --version 2>&1)" "$image" --appimage-extract-and-run --mcp --version
fi
exit $failed
