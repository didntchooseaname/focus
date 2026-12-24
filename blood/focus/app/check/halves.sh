#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
start "$vault"
open_note alpha
ask 'split right'
type_in -M ctrl -k End -m ctrl -s 100 ' Trois.' -s 400
look halves
sleep 1.2
is "a note in both halves is written once" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Trois.\n'
ask 'go to the other side'
type_in -M ctrl -k End -m ctrl -s 100 ' Quatre.' -s 1500
is "the other half writes in the same note" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Trois. Quatre.\n'
open_note accueil
printf 'move 560 200\nwait 100\nclick left\nwait 400\n' | "$pointer" >/dev/null 2>&1 || true
look halves-other
type_in -k F6 -s 300 -k F6 -s 300
look halves-next
type_in -k F12
stop
start "$vault"
look halves-again
type_in -M ctrl -k w -m ctrl -s 400
look halves-closed
end
