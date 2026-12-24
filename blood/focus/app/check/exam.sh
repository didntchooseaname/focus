#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
open_bus
python3 "$(dirname "$0")/notifier.py" "$run/bus" "$run/shown" &
notifier=$!
trap 'kill "$notifier" 2> /dev/null || true; cleanup' EXIT
touch "$run/shown"
mkdir -p "$FOCUS_CONFIG_DIR"
printf '{"ops": {"enabled": true}}' > "$FOCUS_CONFIG_DIR/focus.json"
start "$vault"
ask 'new engagement'
type_in -s 20 Examen -s 200 -k Return -s 2500
close
started=$(date -u -d '-3 hours +20 seconds' +%Y-%m-%dT%H:%M:%SZ)
sed -i "s/^type:.*/type: exam\nexam: bscp\nstarted: \"$started\"/" "$vault/Engagements/Examen/README.md"
start "$vault"
swaymsg -s "$ipc" workspace 2 > /dev/null
holds "nothing is told before" test ! -s "$run/shown"
for _ in 1 2 3 4 5; do soon test -s "$run/shown" && break; done
has "the last hour of an exam is told on the desktop" '^shown 1: .*60' "$run/shown"
swaymsg -s "$ipc" workspace 1 > /dev/null
type_in -k Shift_L -s 500
look exam-ends
end
