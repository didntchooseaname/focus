#!/usr/bin/env bash
set -euo pipefail
usage() {
    cat <<'TEXT'
install-desktop.sh [--obsidian|--no-obsidian] [--replace]
install-desktop.sh --remove

Puts Focus in the menu of the desktop, for this user. From the sources, it copies what tools/build.sh made to
~/.local/lib/focus. From the folder of a release, it leaves the folder where it is. Both ways, ~/.local/bin gets a
link to focus and one to focus-mcp.

  --obsidian     the links that start with obsidian:// open in Focus
  --no-obsidian  gives them back; without either, nothing changes to what was chosen
  --replace      also takes the place of another Focus in the menu and in ~/.local/bin
  --remove       takes Focus away; the notes, the settings and the versions of the notes stay
TEXT
}
root=$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")" && pwd)
links=keep replace=0 remove=0
for option in "$@"; do
    case $option in
    --obsidian) links=take ;;
    --no-obsidian) links=leave ;;
    --replace) replace=1 ;;
    --remove) remove=1 ;;
    -h | --help) usage; exit 0 ;;
    *) echo "unknown option: $option (see --help)" >&2; exit 2 ;;
    esac
done

data=${XDG_DATA_HOME:-$HOME/.local/share}
entry=$data/applications/focus.desktop
icon=$data/icons/hicolor/256x256/apps/focus.png
associations=${XDG_CONFIG_HOME:-$HOME/.config}/mimeapps.list
bin=$HOME/.local/bin
copy=$HOME/.local/lib/focus
scheme=x-scheme-handler/obsidian
if [ -x "$root/bin/focus" ]; then tree=$root; else tree=$copy; fi
case $tree in *[\"\`\$\\%\|\&]*) echo "Focus cannot be started from a folder with this name: $tree" >&2; exit 1 ;; esac
if [ "$links" = take ] && ! command -v xdg-mime > /dev/null; then echo "--obsidian needs xdg-mime (xdg-utils)" >&2; exit 1; fi

ours() {
    [ -e "$1" ] || [ -L "$1" ] || return 0
    if [ -L "$1" ]; then [[ $(readlink "$1") == "$tree"/* ]]; else [ "$1" = "$entry" ] && grep -qxF "TryExec=$tree/bin/focus" "$1"; fi
}
refresh() {
    if command -v update-desktop-database > /dev/null; then update-desktop-database "$data/applications" || true; fi
}
give_links_back() {
    if [ -f "$associations" ]; then sed -i "\|^$scheme=focus\.desktop;\{0,1\}\$|d" "$associations"; fi
}

if [ "$remove" = 1 ]; then
    if [ -e "$entry" ] && ours "$entry"; then rm -f "$entry" "$icon"; give_links_back; refresh; fi
    for name in focus focus-mcp; do
        if [ -L "$bin/$name" ] && ours "$bin/$name"; then rm -f "$bin/$name"; fi
    done
    if [ "$tree" != "$root" ] && [ -x "$copy/bin/focus" ]; then rm -rf "$copy"; fi
    if [ -e "$entry" ]; then echo "The Focus of the menu is another one, and stays: $(sed -n 's/^TryExec=//p' "$entry")"; else echo "Focus is out of the menu"; fi
    exit 0
fi

for file in "$entry" "$bin/focus" "$bin/focus-mcp"; do
    if ! ours "$file" && [ "$replace" = 0 ]; then
        echo "$file belongs to another Focus. Run it again with --replace to take its place." >&2
        exit 1
    fi
done
had_links=0
if [ -f "$entry" ] && ours "$entry" && grep -q "^MimeType=.*$scheme;" "$entry"; then had_links=1; fi

if [ "$tree" != "$root" ]; then
    built=$root/target/focus
    [ -x "$built/bin/focus" ] || { echo "Focus is not built: run tools/build.sh first" >&2; exit 1; }
    if [ -e "$copy" ] && [ ! -x "$copy/bin/focus" ]; then echo "$copy holds something else" >&2; exit 1; fi
    mkdir -p "$(dirname "$copy")"
    rm -rf "$copy.new"
    cp -r "$built" "$copy.new"
    rm -rf "$copy"
    mv "$copy.new" "$copy"
    if command -v nix-store > /dev/null; then
        mkdir -p "$copy/lib/roots"
        { ldd "$copy/bin/focus"; ldd "$copy/bin/focus-mcp"; ldd "$copy/lib/libwgpu_native.so"; cat "$copy/lib/libwgpu_native.so"; } |
            { grep -aoE '/nix/store/[a-z0-9]{32}-[A-Za-z0-9.+_-]+/lib' || true; } | cut -d/ -f1-4 | sort -u | while read -r path; do
            nix-store --realise "$path" --add-root "$copy/lib/roots/${path##*/}" > /dev/null
        done
    fi
fi

mkdir -p "$bin"
for name in focus focus-mcp; do ln -sfn "$tree/bin/$name" "$bin/$name"; done
install -D -m 0644 "$tree/share/icons/hicolor/256x256/apps/focus.png" "$icon"
new=$(mktemp)
trap 'rm -f "$new"' EXIT
sed "s|^Exec=focus |Exec=\"$tree/bin/focus\" |; s|^TryExec=.*|TryExec=$tree/bin/focus|; s|^Icon=.*|Icon=$icon|" \
    "$tree/share/applications/focus.desktop" > "$new"
if [ "$links" = take ] || { [ "$links" = keep ] && [ "$had_links" = 1 ]; }; then sed -i "s|^MimeType=.*|&$scheme;|" "$new"; fi
if command -v desktop-file-validate > /dev/null; then desktop-file-validate "$new"; fi
install -D -m 0644 "$new" "$entry"
refresh
case $links in
take)
    mkdir -p "$(dirname "$associations")"
    xdg-mime default focus.desktop "$scheme" || true
    if [ "$(xdg-mime query default "$scheme")" != focus.desktop ]; then
        echo "The desktop still opens the links of obsidian:// with something else: choose Focus in its settings" >&2
        exit 1
    fi
    ;;
leave) give_links_back ;;
keep) ;;
esac

echo "Focus is in the menu, from $tree"
case :$PATH: in *":$bin:"*) ;; *) echo "$bin is not in PATH: add it to start focus from a terminal" ;; esac
