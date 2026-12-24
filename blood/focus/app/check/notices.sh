#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
open_bus
python3 "$(dirname "$0")/notifier.py" "$run/bus" "$run/shown" &
notifier=$!
python3 -I "$(dirname "$0")/provider.py" "$run/port" "$run/asked" &
provider=$!
trap 'kill "$notifier" "$provider" 2> /dev/null || true; cleanup' EXIT
soon test -s "$run/port"
mkdir -p "$FOCUS_CONFIG_DIR"
printf '{"ai": {"provider": "vllm", "provider_reviewed": true, "endpoints": [{"provider": "vllm", "base_url": "http://127.0.0.1:%s/v1", "model": "m"}]}}' "$(cat "$run/port")" > "$FOCUS_CONFIG_DIR/focus.json"
leave() { swaymsg -s "$ipc" workspace 2 > /dev/null; }
come_back() { swaymsg -s "$ipc" workspace 1 > /dev/null; type_in -k Shift_L; }
touch "$run/shown"

start "$vault"
open_note accu
type_in -M ctrl -M shift -k a -m shift -m ctrl -s 500
type_in -s 20 'Où est le plan ?' -s 200 -k Return -s 1500
holds "a reader who looks at the window gets no notice" test ! -s "$run/shown"
type_in -s 20 'attends un peu' -s 200 -k Return -s 200
leave
holds "the end of an answer is told on the desktop" soon grep -q '^shown 1: ' "$run/shown"
holds "without a word of the note" grep -q '^shown 1: [^\[]*|$' "$run/shown"
come_back
holds "the notice goes when the reader comes back" soon grep -q '^closed 1' "$run/shown"
look notices-back
type_in -s 20 'attends puis crée une note' -s 200 -k Return -s 200
type_in -M ctrl -M shift -k f -m shift -m ctrl -s 200
leave
holds "a question of the assistant is told too" soon grep -q '^shown 2: ' "$run/shown"
kill -USR1 "$notifier"; sleep 0.5
come_back
look notices-pressed
holds "a notice that was pressed is not taken away again" test "$(grep -c closed "$run/shown")" = 1
end
