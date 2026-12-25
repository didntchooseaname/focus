set -euo pipefail
focus=$1 pointer=$2 pictures=${3:-}
[ -z "$pictures" ] || mkdir -p "$pictures"
run=$(mktemp -d "${XDG_RUNTIME_DIR:?}/focus-check.XXXXXX")
cleanup() {
    trap '' INT TERM
    exec 3>&- || true
    kill "${app:-}" 2>/dev/null || true
    kill "${sway:-}" 2>/dev/null || true
    kill "${daemon:-}" 2>/dev/null || true
    kill "${keyboard:-}" 2>/dev/null || true
    wait 2>/dev/null || true
    rm -rf "$run"
}
trap cleanup EXIT
trap 'exit 1' INT TERM
cat > "$run/config" <<C
xwayland ${xwayland:-disable}
output HEADLESS-1 resolution ${size:-1280x820}
seat seat0 fallback true
default_border none
bindsym F12 kill
C
export HOME=$run/home; mkdir -p "$HOME"
mkdir -p "$run/bin"; printf '#!/bin/sh\necho "$@" >> "%s/opened"\n' "$run" > "$run/bin/xdg-open"; chmod +x "$run/bin/xdg-open"
export PATH=$run/bin:$PATH
unset XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME
vault=$run/vault; mkdir -p "$vault/Projets"
printf '# Accueil\n\nVoir [[Alpha]].\n' > "$vault/Accueil.md"
printf '# Alpha\n\nUn.\n\n## Plan\n\nDeux.\n' > "$vault/Projets/Alpha.md"
env -u DISPLAY -u WAYLAND_DISPLAY -u SWAYSOCK XDG_RUNTIME_DIR="$run" WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
    sway -c "$run/config" > "$run/sway.log" 2>&1 &
sway=$!
for _ in $(seq 100); do socket=$(ls "$run" | grep -m1 '^wayland-[0-9]*$' || true); [ -n "$socket" ] && break; sleep 0.05; done
[ -n "${socket:-}" ] || { cat "$run/sway.log"; exit 1; }
unset DBUS_SESSION_BUS_ADDRESS IBUS_ADDRESS XMODIFIERS
export LC_ALL=C.UTF-8 LANG=en_US.UTF-8 LANGUAGE=en
unset DISPLAY
export XDG_RUNTIME_DIR=$run WAYLAND_DISPLAY=$socket FOCUS_CAPTURE_CLASS=focus-capture
export FOCUS_CONFIG_DIR=$run/config.d FOCUS_DATA_DIR=$run/data.d FOCUS_CACHE_DIR=$run/cache.d
ipc=$(ls "$run"/sway-ipc.*)
start() {
    "$focus" "$@" >> "$run/out" 2>&1 &
    app=$!
    for _ in $(seq 100); do swaymsg -s "$ipc" -t get_tree | grep -q '"\(app_id\|class\)": "focus-capture"' && break; sleep 0.1; done
    sleep 1.5
}
stop() {
    for _ in $(seq 60); do kill -0 "$app" 2>/dev/null || return 0; sleep 0.05; done
    if kill "$app" 2>/dev/null; then echo "FAILED: the window did not close"; failed=1; fi
}
open_bus() {
    printf '<busconfig><type>session</type><auth>EXTERNAL</auth><listen>unix:path=%s</listen><policy context="default"><allow send_destination="*"/><allow receive_sender="*"/><allow own="*"/></policy></busconfig>' "$run/bus" > "$run/bus.conf"
    dbus-daemon --nofork --config-file="$run/bus.conf" 2> "$run/bus.log" &
    daemon=$!
    soon test -S "$run/bus" || { echo "FAILED: there is no bus"; cat "$run/bus.log"; exit 1; }
    export DBUS_SESSION_BUS_ADDRESS=unix:path=$run/bus
}
failed=0
type_in() { wtype -s 600 "$@" -s 100; }
ask() { type_in -M ctrl -M shift -k p -m shift -m ctrl -s 300 -s 20 "$1" -s 400 -k Return -s "${2:-900}"; }
look() { [ -z "$pictures" ] || grim "$pictures/$1.png"; }
turns() {
    local shot=$run/$2.png
    for _ in $(seq 20); do
        grim "$shot"
        if ! cmp -s "$shot" "$run/$3.png"; then sleep 0.3; grim "$shot"; echo "ok: $1"; [ -z "$pictures" ] || cp "$shot" "$pictures/"; return; fi
        sleep 0.25
    done
    echo "FAILED: $1: nothing changed"; failed=1
}
is() { if printf -- "$3" | diff - "$vault/$2" > "$run/diff"; then echo "ok: $1"; else echo "FAILED: $1"; cat "$run/diff"; failed=1; fi; }
there() { if [ -e "$vault/$2" ]; then echo "ok: $1"; else echo "FAILED: $1"; ls -R "$vault"; failed=1; fi; }
gone() { if [ ! -e "$vault/$2" ]; then echo "ok: $1"; else echo "FAILED: $1"; failed=1; fi; }
says() { if grep -q -- "$2" "$3"; then echo "ok: $1"; else echo "FAILED: $1"; cat "$3"; failed=1; fi; }
open_note() { type_in -M ctrl -k k -m ctrl -s 300 -s 20 "$1" -s 300 -k Return -s 600; }
open_beside() { type_in -M ctrl -k k -m ctrl -s 300 -s 20 "$1" -s 300 -M ctrl -k Return -m ctrl -s 600; }
at_end() { type_in -M ctrl -k End -m ctrl -s 100 -s 20 "$1" -s 200; }
soon() { for _ in $(seq 50); do "$@" 2> /dev/null && return 0; sleep 0.2; done; return 1; }
has() { soon grep -q -- "$2" "$3" || true; says "$@"; }
becomes() { printf -- "$3" > "$run/wanted"; soon cmp -s "$run/wanted" "$vault/$2" || true; is "$@"; }
holds() { local what=$1; shift; if "$@"; then echo "ok: $what"; else echo "FAILED: $what"; failed=1; fi; }
with() {
    [ -z "${keyboard:-}" ] || { kill "$keyboard"; wait "$keyboard" 2> /dev/null; } || true
    rm -f "$run/keys" "$run/pressed"; mkfifo "$run/keys" "$run/pressed"
    python3 -B "$(dirname "$0")/keyboard.py" "$1" < "$run/keys" > "$run/pressed" & keyboard=$!
    exec 5> "$run/keys" 6< "$run/pressed"
}
press() { echo "$1" >&5; read -r -t 20 <&6; sleep 0.4; }
over_x11() {
    swaymsg -q -s "$ipc" exec "echo \$DISPLAY > '$run/display'"
    soon test -s "$run/display"
    printf '#!/bin/sh\nexec env -u WAYLAND_DISPLAY DISPLAY=%s "%s" "$@"\n' "$(cat "$run/display")" "$focus" > "$run/bin/focus"
    chmod +x "$run/bin/focus"
    focus=$run/bin/focus
}
close() { type_in -k F12; stop; }
end() { type_in -k F12; stop; cat "$run/out"; exit $failed; }
