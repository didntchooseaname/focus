#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
open_bus
trap 'kill "${listener:-}" 2> /dev/null || true; cleanup' EXIT
reads() { python3 -B "$(dirname "$0")/listener.py" "$run/bus" "$@"; }
printf '# Notes\n\n- [ ] faire #projet/alpha\n\n[[Disparue]]\n' > "$vault/Notes.md"
goes_through() {
    local n=1 name
    while name=$(reads turn "$n" 2> /dev/null); do
        sleep 0.4
        reads crowd | sed "s#^#$name: #" >> "$run/crowd"
        look "$1-$n"
        n=$((n + 1))
    done
    [ "$n" -gt "$2" ] || echo "only $((n - 1)) tabs were there" >> "$run/crowd"
}
all_of() {
    : > "$run/crowd"
    rm -rf "$FOCUS_CONFIG_DIR" "$FOCUS_DATA_DIR"; mkdir -p "$FOCUS_CONFIG_DIR"
    swaymsg -s "$ipc" output HEADLESS-1 resolution "$2x700" > /dev/null
    printf '{"general":{"language":"%s"}}' "$1" > "$FOCUS_CONFIG_DIR/focus.json"
    reads listen > "$run/heard" 2>&1 &
    listener=$!
    start "$vault"
    open_note Notes
    type_in -M ctrl -k j -m ctrl -s 300
    goes_through "languages-$1-$2" 8
    type_in -M ctrl -M alt -k b -m alt -m ctrl -s 300
    goes_through "languages-$1-$2-right" 8
    type_in -M ctrl -k comma -m ctrl -s 500
    goes_through "languages-$1-$2-settings" 5
    type_in -k Escape -s 200
    close
    kill "$listener"; wait "$listener" 2> /dev/null || true
    holds "nothing is covered or cut in $1 in $2 points" test ! -s "$run/crowd"
    sort "$run/crowd" | uniq -c | head -n 20
}
for language in ${FOCUS_CHECK_LANGUAGES:-en fr ar zh-CN}; do
    for width in ${FOCUS_CHECK_WIDTHS:-860}; do all_of "$language" "$width"; done
done
end
