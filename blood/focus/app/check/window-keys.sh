#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
for name in A B C D; do printf '# %s\n\n' "$name" > "$vault/Note $name.md"; done
shows() {
    local what=$1 note=$2; shift 2
    type_in "$@" -s 400
    count=$((count + 1)); at_end "x$count"
    has "$what" "x$count" "$vault/Note $note.md"
}
count=0
start "$vault"
for name in a b c d; do open_beside "note $name"; done
shows "the note that opened last shows" D
shows "Ctrl Tab goes to the first after the last" A -M ctrl -k Tab -m ctrl
shows "Ctrl Shift Tab goes back" D -M ctrl -M shift -k Tab -m shift -m ctrl
shows "Ctrl 2 shows the second one" B -M ctrl -k 2 -m ctrl
shows "Ctrl 9 shows the last one" D -M ctrl -k 9 -m ctrl
shows "Ctrl Page Up goes back" C -M ctrl -k Page_Up -m ctrl
shows "Ctrl Page Down goes on" D -M ctrl -k Page_Down -m ctrl
shows "Ctrl W closes it, and its neighbour shows" C -M ctrl -k w -m ctrl
shows "Ctrl Shift T opens it again" D -M ctrl -M shift -k t -m shift -m ctrl
shows "Ctrl Shift Page Up carries it, and it still shows" D -M ctrl -M shift -k Page_Up -m shift -m ctrl
shows "the one it went over is after it" C -M ctrl -k Tab -m ctrl
look window-keys
end
