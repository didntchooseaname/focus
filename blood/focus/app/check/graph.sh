#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf '# Bravo\n\n[[Accueil]] [[Alpha]]\n' > "$vault/Bravo.md"
printf '# Seule\n' > "$vault/Seule.md"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 accueil -s 300 -k Return -s 500
grim "$run/note.png"
type_in -M ctrl -k g -m ctrl -s 1200
turns "Ctrl+G shows the graph" graph note
type_in -k Home -s 300 -k Right -s 200 -k Left -s 400
turns "the arrows light a node" graph-chosen graph
type_in -k Return -s 700
grim "$run/opened.png"
type_in -M ctrl -k End -m ctrl -s 100 ' G.' -s 1500
if [ "$(cat "$vault"/*.md "$vault"/Projets/*.md | grep -c 'G\.$')" = 1 ]; then echo "ok: Enter opens the note"; else echo "FAILED: Enter opens the note"; tail -n 2 "$vault"/*.md "$vault"/Projets/*.md; failed=1; fi
type_in -M ctrl -M alt -k g -m alt -m ctrl -s 1200
turns "the graph of the note is at the side" graph-near opened
type_in -M ctrl -k k -m ctrl -s 300 -s 20 seule -s 300 -k Return -s 1200
turns "it follows the note" graph-alone graph-near
end
