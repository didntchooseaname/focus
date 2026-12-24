#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf -- '# Titre\n\nPremier.\n\n- un\n  - deux\n  - trois\n- quatre\n\n> cite\n\nDernier.\n' > "$vault/Glisse.md"
for i in $(seq 80); do printf -- 'Ligne %s.\n\n' "$i"; done > "$vault/Long.md"
start "$vault"
type_in -M ctrl -k 0 -k k -m ctrl -s 200 -s 20 glis -s 300 -k Return -s 500
exec 3> >("$pointer")
hand() { printf '%s\n' "$@" >&3; sleep 0.5; }
hand "move 400 200" "move 400 163" "move 192 163"
look handle
hand press "move 193 170" "move 194 190" "move 194 215"
look carrying
sleep 1.2
is "nothing is written while an item is carried" Glisse.md '# Titre\n\nPremier.\n\n- un\n  - deux\n  - trois\n- quatre\n\n> cite\n\nDernier.\n'
hand release
sleep 1.2
is "an item goes where it is dropped, with those in it" Glisse.md '# Titre\n\nPremier.\n\n- quatre\n\n> cite\n\n- un\n  - deux\n  - trois\n\nDernier.\n'
type_in -M ctrl -k z -m ctrl -s 1200
is "one undo takes it back" Glisse.md '# Titre\n\nPremier.\n\n- un\n  - deux\n  - trois\n- quatre\n\n> cite\n\nDernier.\n'
hand "move 400 183" "move 192 183" "click left" "move 192 203"
wtype -M shift -s 600 -m shift & hand "wait 200" "click left"; wait $!
look chosen-items
hand press "move 192 210" "move 192 225" "move 192 232"
look carrying-two
hand release
sleep 1.2
is "all that is selected goes at once" Glisse.md '# Titre\n\nPremier.\n\n- un\n- quatre\n  - deux\n  - trois\n\n> cite\n\nDernier.\n'
type_in -M ctrl -k k -m ctrl -s 200 -s 20 long -s 300 -k Return -s 500
hand "move 400 200" "move 400 110" "move 192 110" press "move 192 200" "move 192 400" "move 192 575"
sleep 2
look far
hand release
sleep 1.2
at=$(grep -n '^Ligne 2\.$' "$vault/Long.md" | cut -d: -f1)
if [ "$at" -gt 50 ] && [ "$(grep -c '^Ligne' "$vault/Long.md")" = 80 ]; then echo "ok: the text comes to what is carried at the edge"; else echo "FAILED: the text comes to what is carried at the edge (line $at)"; failed=1; fi
printf -- '- un\n- deux\n' > "$vault/Plus.md"
open_note plus
hand "move 400 86" "move 180 86" "click left"
look plus
type_in -k Escape -k BackSpace -s 100 -s 20 'et demi'
becomes "the plus adds an item under its own" Plus.md '- un\n- et demi\n- deux\n'
hand "move 40 117" "click left"
type_in -M ctrl -k End -m ctrl -s 50 -s 20 ' Clic.'
sleep 2.5
says "a press on a file opens it" ' Clic\.' "$vault/Accueil.md"
exec 3>&-
end
