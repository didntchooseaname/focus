#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf '# Lire\n\nUn mot[^1] et [[Alpha]].\n\n' > "$vault/Lire.md"
for i in $(seq 60); do printf 'Ligne %s.\n\n' "$i"; done >> "$vault/Lire.md"
printf '[^1]: La note du bas.\n' >> "$vault/Lire.md"
cp "$vault/Lire.md" "$run/before"
exec 3> >("$pointer")
hand() { printf '%s\n' "$@" >&3; sleep 0.5; }
start "$vault"
open_note lire
type_in -M ctrl -k e -m ctrl -s 500
grim "$run/reading.png"; look reading
type_in -k Right -s 300
turns "a caret comes in a note that is only read" reading-caret reading
type_in -k Down -k Home -k Right -k Right -k Right -k Right -k Right -k Right -s 300
grim "$run/reading-call.png"; look reading-call
type_in -k Return -s 500
turns "Enter on the number of a footnote shows it" reading-footnote reading-call
type_in -k Home -s 100 -k Return -s 500
turns "and Enter on it goes back" reading-returned reading-footnote
type_in -k End -k Left -k Left -s 300
look reading-moved
type_in -k Return -s 900
look reading-followed
type_in -M ctrl -k e -m ctrl -s 400
at_end ' Lu.'
has "to the line that calls it, whose link is followed" '^Deux\. Lu\.$' "$vault/Projets/Alpha.md"
holds "nothing was written" cmp -s "$run/before" "$vault/Lire.md"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 lire -s 300 -k Return -s 700
look reading-back
exec 3>&-
end
