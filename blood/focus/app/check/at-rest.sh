#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$FOCUS_CONFIG_DIR"
start_told() {
    WAYLAND_DEBUG=client FOCUS_KEEP_STDERR=1 "$focus" "$@" > "$run/out" 2> "$run/wire" &
    app=$!
    for _ in $(seq 100); do swaymsg -s "$ipc" -t get_tree | grep -q '"app_id": "focus-capture"' && break; sleep 0.1; done
    sleep 1.5
}
commits() { grep -cE 'wl_surface[@#][0-9]+\.commit\(' "$run/wire"; }
rests() {
    local before after spent
    sleep 3
    before=$(commits) spent=$(awk '{print $14 + $15}' "/proc/$app/stat")
    sleep 10
    after=$(commits) spent=$(( ($(awk '{print $14 + $15}' "/proc/$app/stat") - spent) * 1000 / $(getconf CLK_TCK) ))
    if [ $((after - before)) -le "$2" ]; then echo "ok: $1: $((after - before)) frames, $spent ms of processor"; else echo "FAILED: $1: $((after - before)) frames, $spent ms of processor"; failed=1; fi
}
start_told "$vault"
[ "$(commits)" -gt 0 ] || { echo "FAILED: the frames cannot be counted"; failed=1; }
open_note alpha
rests "a note rests" 0
type_in -M ctrl -k g -m ctrl -s 6000
rests "the graph rests" 0
type_in -M ctrl -M shift -k a -m shift -m ctrl -s 500
rests "the assistant rests" 0
type_in -k F12; stop
grep -v '^\[' "$run/wire" | head -5 || true
exit $failed
