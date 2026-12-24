#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
{ printf '# Plan\n\nDébut.\n\n### Portée\n\nUn.\n\n'; for i in $(seq 30); do printf 'Ligne %d.\n\n' "$i"; done; printf '## Outils\n\nDeux.\n\n# Fin\n\nTrois.\n'; } > "$vault/Plan.md"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 plan -s 300 -k Return -s 600
ask 'show the outline'
look outline
type_in -k Home -k Down -k Down -s 200 -k Return -s 400 -k End -s 20 ' neufs' -s 1500
says "Enter in the outline puts the caret at the heading" '^## Outils neufs$' "$vault/Plan.md"
look outline-gone
ask 'show the outline'
type_in -k Home -s 100 -k Left -s 300
look outline-folded
type_in -M shift -k F10 -m shift -s 400
look outline-menu
end
