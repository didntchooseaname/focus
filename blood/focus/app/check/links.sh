#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$vault/images"
printf '# Accueil\n\nVoir [[Alpha]], [[Disparue]] et Alpha encore.\n\n![](images/vue.png)\n' > "$vault/Accueil.md"
printf '# Liens\n\n[Idées](Projets/Id%%C3%%A9es%%20neuves.md)\n\n[Plan](Projets/Alpha.md#Plan)\n\n[[Alpha#Suite]]\n\n[Ancienne](Projets/D%%C3%%A9j%%C3%%A0%%20l%%C3%%A0.md)\n' > "$vault/Liens.md"
printf '# Alpha\n\n## Plan\n\nUn.\n\n## Suite\n\nDeux.\n' > "$vault/Projets/Alpha.md"
printf '# Déjà\n' > "$vault/Projets/Déjà là.md"
printf 'image' > "$vault/images/vue.png"; printf 'seule' > "$vault/images/seule.png"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 alpha -s 300 -k Return -s 500
ask 'show the links of the note' 1500
look links
ask 'what is known of the note'
look info
ask 'broken links of the vault' 1200
look broken
type_in -k F12
stop
start "$vault"
ask 'orphan attachments' 1200
look orphans
type_in -k space -s 200 -k Tab -k Tab -s 200 -k Return -s 1200
look orphans-done
gone "an attachment that nothing uses goes to the trash" images/seule.png
there "one that a note shows stays" images/vue.png
type_in -k Escape -s 300
exec 3> >("$pointer")
press() { printf '%s\n' "move 206 $1" "click left" "move 500 400" >&3; sleep 0.9; }
open_note liens
press 163
type_in -M ctrl -k Right -m ctrl -s 200 -s 20 ' Un' -s 2500
says "a link to a heading goes to it" '^## Plan Un' "$vault/Projets/Alpha.md"
open_note liens
press 190
type_in -M ctrl -k Right -m ctrl -s 200 -s 20 ' Deux' -s 2500
says "as a wiki link does" '^## Suite Deux' "$vault/Projets/Alpha.md"
open_note liens
press 217
at_end ' Ouverte.'
has "a link with coded letters opens its note" 'Ouverte' "$vault/Projets/Déjà là.md"
open_note liens
press 136
look link-missing
holds "a note that a link names is not made without a question" test ! -e "$vault/Projets/Idées neuves.md"
printf '%s\n' "move 540 558" "click left" >&3; sleep 1.5
look link-made
there "and is made where the link says" "Projets/Idées neuves.md"
exec 3>&-
end
