#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
umask 022
reached() { find "$1" -mindepth 1 \( -type d ! -perm /077 -prune \) -o ! -type l -perm /077 -printf '%m %P\n'; }
shut() { local open; open=$(reached "$2"); if [ -z "$open" ]; then echo "ok: $1"; else echo "FAILED: $1:"; head -8 <<< "$open"; failed=1; fi; }
right() { [ "$(stat -c %a "$2")" = "$1" ]; }
use() {
    start "$vault"
    open_note alpha
    at_end "$1"
    has "the note is written" "$1" "$vault/Projets/Alpha.md"
    type_in -M ctrl -k equal -m ctrl -s 600
}
named=("$FOCUS_CONFIG_DIR" "$FOCUS_DATA_DIR" "$FOCUS_CACHE_DIR")
mkdir -p "${named[@]}"; chmod 755 "${named[@]}"
printf '{}' > "$FOCUS_CONFIG_DIR/focus.json"; chmod 644 "$FOCUS_CONFIG_DIR/focus.json"
use Trois
if [ -n "$(find "$XDG_RUNTIME_DIR/focus" -type s)" ]; then echo "ok: there are sockets"; else echo "FAILED: no socket"; failed=1; fi
holds "their folder is for the reader alone" right 700 "$XDG_RUNTIME_DIR/focus"
close
for folder in "${named[@]}"; do
    holds "$(basename "$folder"), which the reader named, keeps its rights" right 755 "$folder"
    if [ -n "$(find "$folder" -type f)" ]; then echo "ok: something is kept there"; else echo "FAILED: nothing is kept in $folder"; failed=1; fi
    shut "and others reach nothing in it" "$folder"
done
unset FOCUS_CONFIG_DIR FOCUS_DATA_DIR FOCUS_CACHE_DIR
own=("$HOME/.config/focus" "$HOME/.local/share/focus" "$HOME/.cache/focus")
mkdir -p "${own[@]}" "$HOME/.cache/theirs"; chmod 755 "${own[@]}" "$HOME/.cache/theirs" "$HOME/.config"
use Quatre
close
for folder in "${own[@]}"; do holds "${folder#"$run/"} is closed to the others" right 700 "$folder"; done
holds "the folders around them keep their rights" right 755 "$HOME/.config"
holds "and so does that of another program" right 755 "$HOME/.cache/theirs"
exit $failed
