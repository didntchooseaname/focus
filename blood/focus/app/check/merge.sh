#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf -- '---\ntags: [un]\n---\n# Venue\n\nDe loin.\n' > "$vault/Venue.md"
printf '# Accueil\n\nVoir [[Venue]] et [[Alpha]].\n' > "$vault/Accueil.md"
ask_merge() { ask 'merge current note'; type_in -s 20 "$1" -s 400 -k Return -s 700; }
start "$vault"
open_note venue
ask_merge alpha
look merge
type_in -k Escape -s 500
there "Escape leaves the note" Venue.md
ask_merge alpha
type_in -k Tab -s 200 -k Return -s 700
there "Enter on the button that cancels leaves it too" Venue.md
ask_merge alpha
type_in -k Return -s 1500
soon test ! -e "$vault/Venue.md" || true
gone "Enter alone takes the note away" Venue.md
has "its text is at the end of the other one" 'De loin\.' "$vault/Projets/Alpha.md"
has "its properties too" 'tags:.*un' "$vault/Projets/Alpha.md"
has "the links to it lead to the other one" 'Voir \[\[Alpha[^]]*\]\] et \[\[Alpha' "$vault/Accueil.md"
look merged
at_end ' Fin.'
has "the other note shows, with the keyboard" 'Fin\.' "$vault/Projets/Alpha.md"
end
