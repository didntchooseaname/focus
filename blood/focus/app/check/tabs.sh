#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf '# Bravo\n\nB.\n' > "$vault/Bravo.md"
start "$vault"
for note in accueil bravo alpha; do open_beside "$note"; done
exec 3> >("$pointer")
hand() { printf '%s\n' "$@" >&3; sleep 0.5; }
look tabs
hand "move 376 43" "click left"
type_in -M ctrl -k End -m ctrl -s 100 ' C.' -s 1500
is "a press shows a tab" Bravo.md '# Bravo\n\nB. C.\n'
hand press "move 390 60" "move 450 200" "move 570 300"
look tabs-carried
hand release
look tabs-halves
type_in -M ctrl -k End -m ctrl -s 100 ' D.' -s 1500
is "a tab at the end of the page has a half of it, with the keys" Bravo.md '# Bravo\n\nB. C. D.\n'
hand "move 230 43" press "move 260 43" "move 470 43"
look tabs-between
hand release
look tabs-moved
hand "move 230 43" "click right"
look tabs-menu
type_in -k Escape -s 300
hand "move 230 43" "click middle"
look tabs-closed
exec 3>&-
end
