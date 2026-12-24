#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf '# Double\n\nIci.\n' > "$vault/Double.md"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 double -s 300 -k Return -s 700
grim "$run/copies-none.png"
printf '# Double\n\nAilleurs.\n' > "$vault/Double.sync-conflict-20261128-143005-MFZWI3D.md"
turns "a note says that it has a copy in conflict" copies copies-none
look copies
"$pointer" <<P >/dev/null 2>&1
move 534 78
wait 200
click left
wait 1500
P
turns "both texts show" copies-shown copies
look copies-shown
end
