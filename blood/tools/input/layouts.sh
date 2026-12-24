#!/usr/bin/env bash
set -euo pipefail
probe=$1 keyboard=$2
run=$(mktemp -d "${XDG_RUNTIME_DIR:?}/layouts.XXXXXX")
cleanup() { kill "${app:-}" "${sway:-}" 2>/dev/null || true; wait 2>/dev/null || true; rm -rf "$run"; }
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
export XDG_RUNTIME_DIR=$run WAYLAND_DISPLAY=$socket LC_ALL=en_US.UTF-8
unset DISPLAY

press() {
    "$probe" 2> "$run/events" &
    app=$!
    sleep 1
    printf '%s\n' "wait 1200" "29 42 8" "29 8" "56 42 36" "29 42 36" "29 100 42 8" 58 "56 36" "56 42 36" 58 "wait 200" 1 "wait 200" | "$keyboard" "$1"
    for _ in $(seq 40); do kill -0 "$app" 2>/dev/null || break; sleep 0.05; done
    grep -E '^(key|text) ' "$run/events" | while read -r name bits a b; do
        [ "$name" = text ] && a=$b
        [ "$a" -ge 63232 ] || echo "$name $((bits & 255)) $a $((bits >> 8))"
    done
}

expect() {
    diff <(cat; echo "key 0 27 0") <(press "$1") && echo "$1: ok"
}
expect us <<'W'
key 3 38 55
key 1 55 0
text 6 74 106
key 3 106 106
key 7 38 55
text 4 74 106
text 6 106 0
W
expect fr <<'W'
key 3 55 232
key 1 232 0
text 6 74 106
key 3 106 106
key 3 8542 0
text 4 74 106
text 6 106 0
W
expect ru <<'W'
key 3 63 55
key 1 55 0
text 6 1054 1086
key 3 1054 1086
key 7 63 55
text 4 1054 1086
text 6 1086 0
W
