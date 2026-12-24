#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$FOCUS_CONFIG_DIR"
wants() { printf '{"general":{"language":"%s"},"appearance":{"theme":"%s"}}' "$1" "$2" > "$FOCUS_CONFIG_DIR/focus.json"; }
exec 3> >("$pointer")
hand() { printf '%s\n' "$@" >&3; sleep 0.5; }
printf '# Alpha\n\nUn **gras** et $x^2$.\n\n## Plan\n\n- [ ] deux\n- trois\n\n> cite\n\n## Suite\n\nUne phrase. ^ici\n' > "$vault/Projets/Alpha.md"
printf '# Boucle\n\nAvant.\n\n![[Boucle]]\n' > "$vault/Boucle.md"
printf '# Hote\n\n![[Alpha#Plan]]\n\n![[Alpha#^ici]]\n\n![[Absente]]\n\n![[Boucle]]\n\nFin.\n' > "$vault/Hote.md"
wants en dark
start "$vault"
open_note hote
grim "$run/embeds.png"; look embeds
printf '# Alpha\n\n## Plan\n\n- [x] deux\n- quatre\n- cinq\n\n## Suite\n\nUne autre phrase. ^ici\n' > "$vault/Projets/Alpha.md"
turns "what an embedded note says now shows" embeds-changed embeds
printf '# Absente\n\nLa voici.\n' > "$vault/Absente.md"
turns "a note that comes shows where it was missing" embeds-arrived embeds-changed
type_in -M ctrl -k e -m ctrl -s 700
look embeds-read
type_in -M ctrl -k e -m ctrl -s 500
hand "move 244 137" "click left"; sleep 0.9
look embeds-followed
type_in -M ctrl -k End -m ctrl -s 200 -s 20 ' Suivi.' -s 300
soon grep -q 'Suivi' "$vault/Projets/Alpha.md" || true
says "a press on its name opens the note" 'Suivi' "$vault/Projets/Alpha.md"
is "and nothing of the note around it changed" Hote.md '# Hote\n\n![[Alpha#Plan]]\n\n![[Alpha#^ici]]\n\n![[Absente]]\n\n![[Boucle]]\n\nFin.\n'
close
wants en light
start "$vault"
open_note hote
look embeds-light
close
wants ar dark
printf '# ملاحظة\n\n![[Alpha#Plan]]\n\n![[Boucle]]\n\nنهاية.\n' > "$vault/Hote.md"
start "$vault"
open_note hote
look embeds-arabic
exec 3>&-
end
