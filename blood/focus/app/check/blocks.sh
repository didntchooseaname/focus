#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$vault/Films"
for one in 'Ran 1985' 'Alien 1979' 'Tampopo 1985'; do set -- $one; printf -- '---\nyear: %s\n---\n\n# %s\n' "$2" "$1" > "$vault/Films/$1.md"; done
printf '# Cinéma\n\nAvant la table.\n\n```base\nviews:\n  - type: table\n    name: Films\n    filters: file.inFolder("Films")\n    order:\n      - file.name\n      - year\n```\n\nAprès la table.\n' > "$vault/Cinema.md"
before=$(cat "$vault/Cinema.md")
start "$vault"
open_note cinema
sleep 1
grim "$run/block-table.png"
[ -z "$pictures" ] || cp "$run/block-table.png" "$pictures/"
printf -- '---\nyear: 2026\n---\n\n# Ran\n' > "$vault/Films/Ran.md"
turns "the table of a page follows the vault" block-changed block-table
at_end ' Fin.'
becomes "the words after a table are written where they are" Cinema.md "${before//%/%%} Fin.\n"
end
