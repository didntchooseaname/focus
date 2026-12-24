#!/usr/bin/env bash
set -euo pipefail
probe=$1 keyboard=$2 method=$3
run=$(mktemp -d "${XDG_RUNTIME_DIR:?}/methods-check.XXXXXX")
cleanup() { kill -CONT "${daemon:-}" 2>/dev/null || true; kill "${app:-}" "${daemon:-}" "${sway:-}" 2>/dev/null || true; wait 2>/dev/null || true; rm -rf "$run"; }
trap cleanup EXIT
printf 'xwayland force\noutput HEADLESS-1 resolution 800x600\nseat seat0 fallback true\ndefault_border none\n' > "$run/config"
unset DBUS_SESSION_BUS_ADDRESS XMODIFIERS IBUS_ADDRESS DISPLAY WAYLAND_DISPLAY SWAYSOCK
export XDG_RUNTIME_DIR=$run HOME=$run XDG_CONFIG_HOME=$run/settings
WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 sway -c "$run/config" > "$run/sway.log" 2>&1 &
sway=$!
soon() { for _ in $(seq 100); do if "$@"; then return 0; fi; sleep 0.05; done; echo "never: $*"; cat "$run/sway.log"; return 1; }
has_socket() { socket=$(ls "$run" | grep -m1 '^wayland-[0-9]*$'); }
soon has_socket
swaymsg -q -s "$(ls "$run"/sway-ipc.*)" exec "echo \$DISPLAY > '$run/display'"
soon test -s "$run/display"
failed=0
listen() {
    "$method" "$run/method" >> "$run/told" &
    daemon=$!
    soon test -S "$run/method"
    mkdir -p "$run/settings/ibus/bus"
    printf '# made up\nIBUS_ADDRESS=unix:path=%s\nIBUS_DAEMON_PID=%s\n' "$run/method" "$daemon" > "$run/settings/ibus/bus/$(cat /etc/machine-id)-unix-$(tr -d : < "$run/display")"
}
types() {
    DISPLAY=$(cat "$run/display") LC_ALL=C.UTF-8 "$probe" field 2> "$run/events" &
    app=$!
    sleep 1.5
    printf '%s\n' "wait 1200" "$@" "wait 200" 1 "wait 200" | WAYLAND_DISPLAY=$socket "$keyboard" us
    for _ in $(seq 40); do kill -0 "$app" 2>/dev/null || break; sleep 0.05; done
    if kill "$app" 2>/dev/null; then echo "FAILED: the probe did not stop on Escape"; failed=1; fi
}
received() { grep -E '^(key|text|preedit|commit) ' "$run/events" || true; }
is() { if diff - "$2" > "$run/diff"; then echo "ok: $1"; else echo "FAILED: $1"; cat "$run/diff"; failed=1; fi; }

listen
types 49 23 57 "wait 100" 3 30 48 14 57 "wait 100" 4 30 28 "wait 100"
received > "$run/got"
is "letters show and become a text, and the keys keep their order whatever the time an answer takes" "$run/got" <<'W'
preedit 1 1 1
preedit 2 2 2
preedit 0 0 0
commit 1 6 20320
text 0 0 50
preedit 1 1 1
preedit 2 2 2
preedit 1 1 1
preedit 0 0 0
commit 1 6 20320
text 0 0 122
preedit 1 1 1
preedit 0 0 0
commit 1 1 97
key 0 13 0
key 0 27 0
W

types 2 "wait 50" 45 "wait 1200" 30 57 "wait 100"
received > "$run/got"
is "a key without an answer is written, once, and so are those that come before the answer does" "$run/got" <<'W'
text 0 0 49
text 0 0 120
preedit 1 1 1
preedit 0 0 0
commit 1 6 20320
key 0 27 0
W

: > "$run/told"
types 30 15 "wait 200" 48 57 15 "wait 200" 46 "wait 100"
grep -vE '^(gone|caret)' "$run/told" > "$run/got"
is "the field, the secret and the end of both are told, and a window without a field asks nothing" "$run/got" <<'W'
context
capabilities 9
content 0 0
FocusIn
key 0x61
key 0xff09
content 8 2048
key 0x62
key 0x20
key 0xff09
FocusOut
W
grep -oE '^caret .* [0-9]+ [0-9]+$' "$run/told" | cut -d' ' -f4- | sort -u > "$run/got"
is "the caret has the size of the field" "$run/got" <<'W'
1 16
W

kill -STOP "$daemon"
types 30 48 "wait 100"
received > "$run/got"
is "a daemon that says nothing changes nothing" "$run/got" <<'W'
text 0 0 97
text 0 0 98
key 0 27 0
W
kill -CONT "$daemon"
{ sleep 3.2; kill "$daemon"; } &
types 30 "wait 1000" 48 57 "wait 100"
received > "$run/got"
is "a daemon that ends leaves what it composed as a text, and the keys go on" "$run/got" <<'W'
preedit 1 1 1
preedit 0 0 0
commit 1 1 97
text 0 0 98
key 0 32 0
key 0 27 0
W
exit $failed
