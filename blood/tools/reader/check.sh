#!/usr/bin/env bash
set -euo pipefail
reader=$1 pointer=$2
run=$(mktemp -d "${XDG_RUNTIME_DIR:?}/reader-check.XXXXXX")
cleanup() { kill "${sway:-}" 2>/dev/null || true; wait 2>/dev/null || true; rm -rf "$run"; }
trap cleanup EXIT
cat > "$run/config" <<C
xwayland disable
output HEADLESS-1 resolution 800x600
seat seat0 fallback true
default_border none
bindsym F12 kill
C
printf '# Titre\n\nUn mot.\n\n- a\n' > "$run/note.md"
env -u DISPLAY -u WAYLAND_DISPLAY -u SWAYSOCK XDG_RUNTIME_DIR="$run" WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
    sway -c "$run/config" > "$run/sway.log" 2>&1 &
sway=$!
for _ in $(seq 100); do socket=$(ls "$run" | grep -m1 '^wayland-[0-9]*$' || true); [ -n "$socket" ] && break; sleep 0.05; done
[ -n "${socket:-}" ] || { cat "$run/sway.log"; exit 1; }
unset DISPLAY
export XDG_RUNTIME_DIR=$run WAYLAND_DISPLAY=$socket
"$reader" "$run/note.md" > "$run/got" 2> "$run/errors" &
app=$!
ipc=$(ls "$run"/sway-ipc.*)
for _ in $(seq 100); do swaymsg -s "$ipc" -t get_tree | grep -q '"app_id": "focus-capture"' && break; sleep 0.1; done
sleep 1
"$pointer" <<'P'
move 400 450
wait 200
click left
wait 200
P
wtype -s 1200 -k BackSpace -k Return -s 20 b -k Return -k Tab -s 20 'cé' -k Return -k Return -k Return -s 20 'la fin' -s 50 -M ctrl -k Home -m ctrl -k End -s 20 '!' \
    -k Down -k End -M shift -k Left -k Left -m shift -s 20 x -M ctrl -k z -m ctrl -s 200 -k F12 -s 100
for _ in $(seq 60); do kill -0 "$app" 2>/dev/null || break; sleep 0.05; done
kill "$app" 2>/dev/null && echo "the reader did not stop"
printf '# Titre!\n\nUn mot.\n\n- a\n- b\n  - cé\n\nla fin' | diff - "$run/got" && echo "reader: ok" || { cat "$run/errors"; exit 1; }
