#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
here=$(dirname "$0")
open_bus
trap 'kill "${portal:-}" "${held:-}" 2> /dev/null || true; cleanup' EXIT
wtype -s 300000 & held=$!
echo 1 > "$run/scheme"
python3 "$here/portal.py" "$run/bus" "$run/scheme" "$run/asked" & portal=$!
sleep 0.5
mkdir -p "$FOCUS_CONFIG_DIR"
python3 -I "$here/films.py" "$vault"
{ printf '# Cinema\n\n![[film.gif]]\n\n![[film.webp]]\n\n'; for i in $(seq 120); do printf 'Ligne %s.\n\n' "$i"; done; } > "$vault/Cinema.md"
start_told() {
    WAYLAND_DEBUG=client FOCUS_KEEP_STDERR=1 "$focus" "$@" > "$run/out" 2> "$run/wire" &
    app=$!
    for _ in $(seq 100); do swaymsg -s "$ipc" -t get_tree | grep -q '"app_id": "focus-capture"' && break; sleep 0.1; done
    sleep 1.5
}
commits() { grep -cE 'wl_surface[@#][0-9]+\.commit\(' "$run/wire"; }
frames() {
    local before spent
    sleep 1.5
    before=$(commits) spent=$(awk '{print $14 + $15}' "/proc/$app/stat")
    sleep 4
    got=$(($(commits) - before)) cost=$(( ($(awk '{print $14 + $15}' "/proc/$app/stat") - spent) * 1000 / $(getconf CLK_TCK) ))
}
moves() { frames; if [ "$got" -ge 15 ] && [ "$got" -le "$2" ]; then echo "ok: $1: $got frames in four seconds, $cost ms of processor"; else echo "FAILED: $1: $got frames in four seconds"; failed=1; fi; }
rests() { frames; if [ "$got" -eq 0 ]; then echo "ok: $1: $cost ms of processor"; else echo "FAILED: $1: $got frames in four seconds"; failed=1; fi; }
start_told "$vault"
open_note cinema
grim "$run/films.png"; look films
moves "the films of a note play" 120
grim "$run/films-later.png"; look films-later
holds "and show other images" test "$(cmp "$run/films.png" "$run/films-later.png" > /dev/null; echo $?)" = 1
type_in -M ctrl -k End -m ctrl
rests "what is out of sight does not"
type_in -M ctrl -k Home -m ctrl
moves "they play again when they are seen" 120
swaymsg -s "$ipc" workspace 2 > /dev/null
rests "nor when the window is behind"
swaymsg -s "$ipc" workspace 1 > /dev/null
moves "and play when it is back" 120
type_in -M ctrl -k k -m ctrl -s 300 -s 20 film.gif -s 300 -k Return -s 1200
look films-viewer
moves "the viewer plays a film" 50
type_in -k plus -k plus
look films-larger
moves "and goes on when it is seen larger" 50
echo 1 > "$run/scheme.motion"; kill "$portal"; sleep 0.3
close
python3 "$here/portal.py" "$run/bus" "$run/scheme" "$run/asked" & portal=$!
sleep 0.5
start_told "$vault"
open_note cinema
rests "they are still when the desktop asks for less motion"
close
rm "$run/scheme.motion"
printf '{"appearance":{"reduce_motion":true}}' > "$FOCUS_CONFIG_DIR/focus.json"
start_told "$vault"
open_note cinema
look films-still
rests "and when the settings do"
type_in -k F12; stop
grep -v '^\[' "$run/wire" | head -5 || true
exit $failed
