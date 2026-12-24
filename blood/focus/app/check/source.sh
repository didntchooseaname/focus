#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf '# Accueil\n\nVoir **ceci**.\n\n[[Alpha#Plan]]' > "$vault/Accueil.md"
start "$vault"
open_note accu
ask 'Switch to Edit' 600
look source
at_end ' Fin.'
has "a note is written as it is in the file" '^\[\[Alpha#Plan\]\] Fin\.$' "$vault/Accueil.md"
type_in -M ctrl -k e -m ctrl -s 400
look source-read
type_in -s 20 'perdu' -s 2500
holds "nothing is written where the note is only read" sh -c "! grep -q perdu '$vault/Accueil.md'"
type_in -M ctrl -k e -m ctrl -s 400
look source-again
type_in -s 20 ' Encore.' -s 200
has "a note that was only read is written in again at once" 'Encore\.' "$vault/Accueil.md"
ask 'Switch to Live' 600
type_in -M ctrl -k End -m ctrl -s 100 -k Home -s 100 -k Right -k Right -k Right -s 100 -M alt -k Return -m alt -s 900
look source-followed
type_in -k End -s 100 -s 20 ' Suivi' -s 200
has "Alt+Enter goes where the link at the caret leads" '^## Plan Suivi$' "$vault/Projets/Alpha.md"
end
