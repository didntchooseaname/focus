#!/usr/bin/env bash
set -euo pipefail
probe=$1 pointer=$2
run=$(mktemp -d "${XDG_RUNTIME_DIR:?}/input-check.XXXXXX")
cleanup() { kill "${sway:-}" 2>/dev/null || true; wait 2>/dev/null || true; rm -rf "$run"; }
trap cleanup EXIT
cat > "$run/config" <<C
xwayland disable
output HEADLESS-1 resolution 800x600
seat seat0 fallback true
default_border none
C
env -u DISPLAY -u WAYLAND_DISPLAY -u SWAYSOCK XDG_RUNTIME_DIR="$run" WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
    sway -c "$run/config" > "$run/sway.log" 2>&1 &
sway=$!
for _ in $(seq 100); do socket=$(ls "$run" | grep -m1 '^wayland-[0-9]*$' || true); [ -n "$socket" ] && break; sleep 0.05; done
[ -n "${socket:-}" ] || { cat "$run/sway.log"; exit 1; }
unset DISPLAY
export XDG_RUNTIME_DIR=$run WAYLAND_DISPLAY=$socket
LC_ALL=${PROBE_LOCALE:-en_US.UTF-8} "$probe" 2> "$run/events" &
app=$!
sleep 1
wtype -s 1200 a é -k dead_circumflex -k e -k dead_diaeresis -k space -k dead_acute -k x -k y -M ctrl -k s -m ctrl -s 100
"$pointer" <<'P'
move 100 100
wait 200
move 200 150
click left
click right
click middle
wheel 0 1
wheel 1 0
fingers 0 10
lift
P
wtype -s 1200 -k Escape -s 100
for _ in $(seq 40); do kill -0 "$app" 2>/dev/null || break; sleep 0.05; done
kill "$app" 2>/dev/null && echo "the probe did not stop on Escape"
grep -E '^(down|up|scroll|key|text|preedit|commit) ' "$run/events" > "$run/got" || { cat "$run/events" "$run/sway.log"; exit 1; }
diff - "$run/got" <<'W' && echo "input: ok"
text 0 0 97
key 0 32 0
text 0 0 233
preedit 1 1 1
preedit 0 0 0
text 0 0 234
preedit 2 2 2
preedit 0 0 0
text 0 0 34
preedit 2 2 2
preedit 0 0 0
text 0 0 180
text 0 0 120
text 0 0 121
key 1 115 0
down 0 3200 2400
up 0 3200 2400
down 65536 3200 2400
up 65536 3200 2400
down 131072 3200 2400
up 131072 3200 2400
scroll 0 0 -1536
scroll 0 -1536 0
scroll 4194304 0 -160
scroll 4521984 0 0
key 0 27 0
W
