#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
start "$vault"
open_note accueil
caught() { for i in $(seq 14); do grim "$run/$1-$i.png"; [ -z "$pictures" ] || cp "$run/$1-$i.png" "$pictures/"; done; }
type_in -M ctrl -M shift -k b -m shift -m ctrl &
caught out
wait "$!" || true
type_in -M ctrl -M shift -k f -m shift -m ctrl -s 20 alpha &
caught in
wait "$!" || true
type_in -s 600 -k Return -s 900
at_end ' Trouvée.'
has "a panel that opens has the keyboard at once" Trouvée "$vault/Projets/Alpha.md"
type_in -M ctrl -k k -m ctrl -s 400
type_in -k Escape &
caught palette
wait "$!" || true
type_in -M ctrl -k k -m ctrl -s 300 -k Escape -s 5 ' Vite.' -s 2500
has "the keys go to the note as soon as the palette is closed" Vite "$vault/Projets/Alpha.md"
end
