#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
other=$run/autre; mkdir -p "$other"; printf '# Loin\n\nLa-bas.\n' > "$other/Loin.md"
start "$other"
start "$vault"
launch() {
    local what=$1 said; shift
    if said=$(timeout 8 "$focus" "$@" 2>&1); then echo "ok: $what"; else echo "FAILED: $what: $? $said"; failed=1; fi
    sleep 0.8
}
launch "a file goes to the window that is open" "$vault/Projets/Alpha.md"
type_in -M ctrl -k End -m ctrl -s 100 ' Trois.' -s 1500
is "it shows there, with the keyboard" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Trois.\n'
launch "a line is captured from a terminal" capture "Une ligne"
says "it is in the note of the day" "Une ligne" "$vault/$(date +%F).md"
launch "an address asks before it writes" "obsidian://new?vault=vault&file=Venu&content=Du%20dehors"
gone "nothing is written yet" Venu.md
look asked
type_in -k Return -s 600
gone "Enter writes nothing: the keyboard is on the button that leaves" Venu.md
launch "the address comes again" "obsidian://new?vault=vault&file=Venu&content=Du%20dehors"
type_in -k Tab -s 200 -k Return -s 900
is "a yes writes the note" Venu.md 'Du dehors\n'
look asked-written
launch "an address of another vault" "obsidian://open?vault=autre&file=Loin"
look asked-elsewhere
type_in -k Tab -s 200 -k Return -s 2500
look elsewhere
type_in -M ctrl -k End -m ctrl -s 100 ' Ici.' -s 1500
if grep -q 'Ici.' "$other/Loin.md"; then echo "ok: a yes goes there, and shows the note"; else echo "FAILED: a yes goes there"; cat "$other/Loin.md"; failed=1; fi
end
