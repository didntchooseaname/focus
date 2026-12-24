#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
open_bus
trap 'kill "${portal:-}" 2> /dev/null || true; cleanup' EXIT
echo 2 > "$run/scheme"
python3 "$(dirname "$0")/portal.py" "$run/bus" "$run/scheme" "$run/asked" &
portal=$!
sleep 0.5
mkdir -p "$FOCUS_CONFIG_DIR"
shows() { [ "$(grim -t ppm - | tail -c 3 | od -An -tu1 | awk '{ print ($1 + $2 + $3 > 384) ? "light" : "dark" }')" = "$1" ]; }
wants() { printf '{"appearance":{"theme":"%s"}}' "$1" > "$FOCUS_CONFIG_DIR/focus.json"; }
desktop_is() { echo "$1" > "$run/scheme"; kill -USR1 "$portal"; }

wants dark
start "$vault"
holds "a reader who chose dark has it on a light desktop" shows dark
holds "and the desktop is not asked" test ! -e "$run/asked"
close
wants system
start "$vault"
holds "a light desktop gives a light window" soon shows light
look theme-light
desktop_is 1
holds "it turns dark with the desktop" soon shows dark
look theme-dark
desktop_is 2
holds "and light again" soon shows light
desktop_is 0
holds "without a wish of the desktop it is dark" soon shows dark
end
