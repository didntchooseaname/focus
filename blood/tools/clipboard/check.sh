#!/usr/bin/env bash
set -euo pipefail
probe=$1 pointer=$2 other=$3 outer=${DISPLAY:-}
run=$(mktemp -d "${XDG_RUNTIME_DIR:?}/clipboard-check.XXXXXX")
cleanup() { kill -CONT $(jobs -p) 2>/dev/null || true; kill $(jobs -p) 2>/dev/null || true; wait 2>/dev/null || true; rm -rf "$run"; }
trap cleanup EXIT
cat > "$run/config" <<C
xwayland force
output HEADLESS-1 resolution 800x600
seat seat0 fallback true
default_border none
focus_on_window_activation focus
exec env > $run/env
C
env -u DISPLAY -u WAYLAND_DISPLAY -u SWAYSOCK XDG_RUNTIME_DIR="$run" WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
    sway -c "$run/config" > "$run/sway.log" 2>&1 &
for _ in $(seq 100); do grep -qs '^DISPLAY=' "$run/env" && break; sleep 0.05; done
socket=$(sed -n 's/^WAYLAND_DISPLAY=//p' "$run/env") display=$(sed -n 's/^DISPLAY=//p' "$run/env")
[ -n "$socket" ] && [ -n "$display" ] && [ "$display" != "$outer" ] || { cat "$run/sway.log"; exit 1; }
export XDG_RUNTIME_DIR=$run WAYLAND_DISPLAY=$socket
SWAYSOCK=$(sed -n 's/^SWAYSOCK=//p' "$run/env"); export SWAYSOCK
: > "$run/said"
mkfifo "$run/orders"; exec 3<> "$run/orders"
unset DISPLAY

small=$run/small.png big=$run/big.png huge=$run/huge.png out=$run/out.png bad=0
head -c 5000 /dev/urandom > "$small"
head -c 24000000 /dev/urandom > "$big"
head -c $((64 * 1024 * 1024 + 1)) /dev/zero > "$huge"
printf '%s\r\n' '# a comment' 'file:///notes/a%20b.md' 'file://localhost/caf%C3%A9.png' 'file://elsewhere/no.md' \
    'https://example.org/no.md' 'file:///100%25.txt' > "$run/uris"
printf 'copy\nfile:///notes/a%%20b.md\nfile:///c.png' > "$run/gnome"

files='/notes/a b#%.md|/notes/café'

expect() { [ "$2" = "$3" ] && echo "  ok: $1" || { echo "  WRONG: $1: got '$2', not '$3'"; bad=1; }; }
after() { for _ in $(seq 100); do [ "$(wc -l < "$run/said")" -gt "$1" ] && break; sleep 0.05; done; sleep 0.1; tail -n +$(($1 + 1)) "$run/said"; }
ask() { local n; n=$(wc -l < "$run/said"); echo "$1" >&3; after "$n"; }
copy() { { echo 'move 200 150'; echo 'wait 50'; echo 'click left'; echo 'wait 100'; } | "$pointer"; ask "$1"; }
offering=
offer() {
    [ -z "$offering" ] || { kill "$offering" && wait "$offering"; } 2>/dev/null || true
    "$other" copy "$@" > /dev/null & offering=$!
    sleep 0.7
    { echo 'move 600 300'; echo 'wait 100'; echo 'click left'; echo 'wait 300'; echo 'move 200 150'; echo 'wait 50'; echo 'click left'; echo 'wait 100'; } | "$pointer"
}
drag() {
    local n; n=$(wc -l < "$run/said")
    "$other" drag "$1" "$2" > "$run/dragged" & local source=$!
    sleep 0.7
    { echo 'move 600 300'; echo 'wait 100'; echo press; echo 'wait 100'; echo 'move 500 300'; for place in "${@:3}"; do echo 'wait 50'; echo "move $place"; done; echo 'wait 100'; echo release; echo 'wait 400'; } | "$pointer"
    kill "$source" 2>/dev/null || true; wait "$source" 2>/dev/null || true
    { tail -n +$((n + 1)) "$run/said"; cat "$run/dragged"; } | tr '\n' ';'
}

offered() { { wl-paste --list-types 2>&1 || true; } | grep -xE 'text/(plain|html)|x-kde-.*|Nothing is copied|No selection' | sort | tr '\n' ' '; }

read_apart() {
    { sleep 0.7; echo picture; sleep 5; echo quit; } | env "$@" "$probe" "$small" "$run/pasted" 2>&1 | grep -v ready
}

focused() {
    swaymsg -t get_tree | python3 -c 'import json, sys
def find(node):
    if node.get("focused"): return node.get("app_id") if node.get("app_id") == "other" else node["name"]
    return next(filter(None, map(find, node["nodes"])), None)
print(find(json.load(sys.stdin)))'
}

check() {
    echo "$1"
    : > "$run/said"
    env "${@:2}" "$probe" "$small" "$out" < "$run/orders" 2> "$run/said" & local app=$!
    expect 'the window opens' "$(after 0)" 'ready'
    wl-copy --type image/png < "$small"
    expect 'a picture is read' "$(ask picture)" 'picture 5000'
    cmp "$small" "$out" || bad=1
    expect 'any kind may be a picture' "$(ask any)" 'picture 5000'
    expect 'a picture has no files' "$(ask files)" 'other image/png'
    wl-copy --type image/png < "$big"
    expect 'a large picture is read' "$(ask picture)" 'picture 24000000'
    cmp "$big" "$out" || bad=1
    wl-copy --type image/png < "$huge"
    local limit; limit=$(ask picture)
    expect 'a picture has a limit' "${limit%%,*}" 'too large'
    wl-copy --type image/jpeg < "$small"
    expect 'a picture of another kind is named' "$(ask picture)" 'other image/jpeg'
    wl-copy --type text/uri-list < "$run/uris"
    expect 'files are read' "$(ask files)" 'files /notes/a b.md|/café.png|/100%.txt'
    expect 'any kind may be files' "$(ask any)" 'files /notes/a b.md|/café.png|/100%.txt'
    wl-copy --type x-special/gnome-copied-files < "$run/gnome"
    expect 'files of GNOME are read' "$(ask files)" 'files /notes/a b.md|/c.png'
    expect 'files have no picture' "$(ask picture)" 'other x-special/gnome-copied-files'
    wl-copy 'some words'
    expect 'a text is neither' "$(ask any | grep -o '^other .*text/plain' | cut -d ' ' -f 1)" 'other'
    wl-copy --type text/html '<b>words</b>'
    expect 'a page is read' "$(ask page)" 'page <b>words</b>'
    expect 'any kind may be a page' "$(ask any)" 'page <b>words</b>'
    { printf '\xff\xfe'; printf '<i>caf\u00e9 \U0001f600</i>' | iconv -t UTF-16LE; } | wl-copy --type text/html
    expect 'a page in UTF-16 is read' "$(ask page)" 'page <i>café 😀</i>'
    offer image/png picture text/html '<img>'
    expect 'a picture comes before the page around it' "$(ask any)" 'picture 7'
    expect 'the page around it can be read' "$(ask page)" 'page <img>'
    offer image/png picture text/html '<table>' text/plain cells
    expect 'a page with a text comes before its picture' "$(ask any)" 'page <table>'
    wl-copy 'some words'
    expect 'a text is still read' "$(ask text)" 'text some words'
    wl-copy --foreground --type image/png < "$small" & local mute=$!
    sleep 0.3; kill -STOP "$mute"
    expect 'a program that does not answer is given up, and the window goes on' "$(ask picture)" 'silent, late, awake'
    kill -CONT "$mute"
    expect 'a picture is copied' "$(copy copy)" 'copied'
    expect 'it is offered as a picture alone' "$(wl-paste --list-types | grep / | sort | tr '\n' ' ')" 'image/png '
    wl-paste --type image/png > "$run/pasted"; cmp "$small" "$run/pasted" || bad=1
    expect 'the window reads its own picture' "$(ask picture)" 'picture 5000'
    expect 'a picture has no text' "$(ask text)" 'text none'
    expect 'a page is copied' "$(copy 'copy page')" 'copied'
    expect 'it is offered as a page and as a text' "$(wl-paste --list-types | grep -xE 'text/(html|plain)' | sort | tr '\n' ' ')" 'text/html text/plain '
    expect 'another program reads the page' "$(wl-paste --type text/html)" '<b>some words</b>'
    expect 'and the text' "$(wl-paste --type text/plain)" 'some words'
    expect 'the window reads its own page' "$(ask any)" 'page <b>some words</b>'
    expect 'and its own text' "$(ask text)" 'text some words'
    expect 'its page is no picture' "$(ask picture)" 'other text/html|text/plain'
    expect 'files are copied' "$(copy "copy files $files")" 'copied'
    expect 'they are offered as files and as a text' "$(wl-paste --list-types | grep -xE 'text/(uri-list|plain)|x-special/.*' | sort | tr '\n' ' ')" 'text/plain text/uri-list x-special/gnome-copied-files '
    expect 'another program reads their addresses' "$(wl-paste --no-newline --type text/uri-list | tr '\r\n' '|')" 'file:///notes/a%20b%23%25.md||file:///notes/caf%C3%A9||'
    expect 'a file manager of GNOME too' "$(wl-paste --no-newline --type x-special/gnome-copied-files | od -An -c | tr -d ' \n')" 'copy\nfile:///notes/a%20b%23%25.md\nfile:///notes/caf%C3%A9'
    expect 'and an editor their paths' "$(wl-paste --no-newline --type text/plain | tr '\n' '|')" "$files"
    expect 'the window reads its own files' "$(ask files)" "files $files"
    expect 'any kind may be its own files' "$(ask any)" "files $files"
    expect 'its files have a text' "$(ask text | tr '\n' '|')" "text $files|"
    expect 'its files are no picture' "$(ask picture)" 'other text/uri-list|x-special/gnome-copied-files|text/plain'
    expect 'a path that does not start from the root is refused' "$(ask 'copy files a.md')" 'not copied'
    expect 'a secret is copied' "$(copy 'copy secret hunter2')" 'copied'
    if [ "$1" = Wayland ]; then
        expect 'it is offered as a text with the mark of a secret' "$(offered)" 'text/plain x-kde-passwordManagerHint '
        expect 'the mark says so' "$(wl-paste --no-newline --type x-kde-passwordManagerHint)" 'secret'
    fi
    expect 'another program reads it' "$(wl-paste --no-newline --type text/plain)" 'hunter2'
    expect 'the window reads its own secret' "$(ask text)" 'text hunter2'
    expect 'a secret is no page' "$(ask any)" 'other text/plain'
    expect 'it is forgotten' "$(ask forget)" 'forgotten'
    expect 'nothing is left of it' "$(offered)" 'Nothing is copied '
    expect 'in the window either' "$(ask text)" 'text none'
    expect 'it is forgotten once' "$(ask forget)" 'left as it is'
    expect 'a secret is copied again' "$(copy 'copy secret hunter3')" 'copied'
    wl-copy 'some words'
    expect 'what another program copied since is left' "$(ask forget)" 'left as it is'
    expect 'and is still there' "$(wl-paste --no-newline)" 'some words'
    expect 'a secret is copied before a page' "$(copy 'copy secret hunter4')" 'copied'
    expect 'the page takes its place' "$(copy 'copy page')" 'copied'
    expect 'what the window copied since is left' "$(ask forget)" 'left as it is'
    expect 'and can be read' "$(offered)" 'text/html text/plain '
    expect 'a secret is copied before the keyboard goes' "$(copy 'copy secret hunter5')" 'copied'
    "$other" token > "$run/token" & local thief=$!
    sleep 0.7
    { echo 'move 600 300'; echo 'wait 100'; echo press; echo 'wait 100'; echo release; echo 'wait 300'; } | "$pointer"
    expect 'another window has taken the keyboard' "$(focused)" 'other'
    expect 'the secret is forgotten without it' "$(ask forget)" 'forgotten'
    expect 'and nothing is left' "$(offered)" 'Nothing is copied '
    kill "$thief"; wait "$thief" 2>/dev/null || true
    expect 'files are dropped' "$(drag text/uri-list $'file:///notes/a%20b.md\r\nfile:///c.png\r\n' '200 150' '210 160')" 'over;moved;dropped /notes/a b.md|/c.png at 210.0 160.0;finished;'
    expect 'files that go away are left' "$(drag text/uri-list 'file:///c.png' '200 150' '600 300')" 'over;left;cancelled;'
    expect 'a text is not dropped' "$(drag text/plain 'some words' '200 150')" 'cancelled;'
    cp "$big" "$small"
    expect 'a large picture is copied' "$(copy copy)" 'copied'
    if [ "$1" = X11 ]; then expect 'another window reads it' "$(read_apart "${@:2}")" 'picture 24000000'
    else wl-paste --type image/png | { sleep 1; cat; } > "$run/pasted"; fi
    cmp "$big" "$run/pasted" || bad=1
    head -c 5000 "$big" > "$small"
    "$other" token > "$run/token" & local source=$!
    sleep 0.7
    { echo 'move 600 300'; echo 'wait 100'; echo press; echo 'wait 100'; echo release; echo 'wait 300'; } | "$pointer"
    expect 'another window has the keyboard' "$(focused)" 'other'
    local n; n=$(wc -l < "$run/said")
    if [ "$1" = Wayland ]; then
        echo 'forward no-token' >&3
        expect 'any token is passed on' "$(after "$n")" 'asked to come forward'
        expect 'the desktop refuses one that it did not give' "$(focused)" 'other'
        n=$((n + 1))
    fi
    echo "forward $(cat "$run/token")" >&3
    expect 'the token of the other program is passed on' "$(after "$n")" 'asked to come forward'
    expect 'the window came forward' "$(focused)" 'clipboard-probe'
    kill "$source"; wait "$source" 2>/dev/null || true
    echo quit >&3
    for _ in $(seq 40); do kill -0 "$app" 2>/dev/null || break; sleep 0.05; done
    if kill "$app" 2>/dev/null; then echo '  WRONG: the probe did not stop'; bad=1; fi
}
[ "${ONLY:-Wayland}" != Wayland ] || check Wayland WAYLAND_DISPLAY="$socket"
[ "${ONLY:-X11}" != X11 ] || check X11 -u WAYLAND_DISPLAY DISPLAY="$display"
[ "$bad" = 0 ] && echo 'clipboard: ok'
exit "$bad"
