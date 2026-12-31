#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
for name in Un Deux Trois Quatre; do printf '# Find\n\nalpha one, alpha two.\n\nalpha three.\n' > "$vault/$name.md"; done
replace() { type_in -M ctrl -k h -m ctrl -s 300; }
start "$vault"
open_note un
replace; type_in -s 20 alpha -s 300; replace; type_in -s 20 OMEGA -s 200 -k Return -s 300
look replace
becomes "the first of the words is replaced" Un.md '# Find\n\nOMEGA one, alpha two.\n\nalpha three.\n'
type_in -k Escape -s 200

open_note deux
replace; type_in -M ctrl -k a -m ctrl -s 20 alpha -s 300 -k Return -s 200; replace
type_in -M ctrl -k a -m ctrl -s 20 OMEGA -s 200 -k Return
becomes "or the one where Enter went" Deux.md '# Find\n\nalpha one, OMEGA two.\n\nalpha three.\n'
type_in -k Escape -s 200

open_note trois
replace; type_in -M ctrl -k a -m ctrl -s 20 alpha -s 300 -k Return -s 300
printf '# Find\n\nAbove, a line.\n\nalpha one, alpha two.\n\nalpha three.\n' > "$vault/Trois.md"
sleep 1.5
replace; type_in -M ctrl -k a -m ctrl -s 20 OMEGA -s 200 -k Return
look replace-moved
becomes "it is still that one when another program wrote above it" Trois.md '# Find\n\nAbove, a line.\n\nalpha one, OMEGA two.\n\nalpha three.\n'
type_in -k Escape -s 200

open_note quatre
replace; type_in -M ctrl -k a -m ctrl -s 20 alpha -s 300; replace
type_in -M ctrl -k a -m ctrl -s 20 OMEGA -s 200 -M ctrl -k Return -m ctrl
becomes "all of them are replaced at once" Quatre.md '# Find\n\nOMEGA one, OMEGA two.\n\nOMEGA three.\n'
type_in -k Escape -s 200 -M ctrl -k z -m ctrl
becomes "and one undo brings them all back" Quatre.md '# Find\n\nalpha one, alpha two.\n\nalpha three.\n'

type_in -k Escape -s 200 -M ctrl -k f -m ctrl -s 300 -M ctrl -k a -m ctrl -s 20 'gras italique' -s 300
printf 'move 237 69\nwait 200\nclick left\nclick left\nwait 300\n' | "$pointer" > /dev/null 2>&1
type_in -M ctrl -k c -m ctrl
holds "two clicks in a field take the word under them" test "$(wl-paste -n)" = italique
printf 'move 202 69\nwait 200\npress\nwait 100\nmove 215 69\nwait 100\nmove 300 69\nwait 100\nrelease\nwait 300\n' | "$pointer" > /dev/null 2>&1
type_in -M ctrl -k c -m ctrl
look field-dragged
holds "a drag in a field takes what it goes over" test "$(wl-paste -n)" = "ras italique"
end
