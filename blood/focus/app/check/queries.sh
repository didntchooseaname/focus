#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$vault/Films"
for one in 'Ran 1985' 'Alien 1979'; do set -- $one; printf -- '---\nyear: %s\n---\n\n# %s\n\nSeen in a small cinema.\n' "$2" "$1" > "$vault/Films/$1.md"; done
printf 'views:\n  - type: table\n    name: Films\n    filters: file.inFolder("Films")\n    order:\n      - file.name\n      - year\n' > "$vault/Films.base"
printf '# Found\n\n```query\nsmall cinema\n```\n' > "$vault/Found.md"
printf '# Nothing\n\n```query\nzzqqxx\n```\n' > "$vault/Nothing.md"
printf '# Embedded\n\n![[Films.base]]\n' > "$vault/Embedded.md"
press() { printf 'move %s %s\nwait 150\nclick left\nwait 200\n' "$1" "$2" | "$pointer"; sleep 0.6; }
start "$vault"
open_note nothing; sleep 1; grim "$run/query-none.png"
printf '# Ran\n\nSeen in a small cinema, zzqqxx.\n' > "$vault/Films/Ran.md"
turns "a query block that found nothing follows the vault" query-found query-none
open_note embedded; sleep 1; grim "$run/base-embedded.png"
printf -- '---\nyear: 2026\n---\n\n# Alien\n\nSeen in a small cinema.\n' > "$vault/Films/Alien.md"
turns "the table of an embedded base follows the vault" base-changed base-embedded
open_note found; sleep 1; grim "$run/query-block.png"
press 533 140
turns "a query block sends its words to the search" query-looked query-block
press 387 223
at_end ' Again.'
becomes "a press on a line of a query block opens its note" Films/Alien.md '---\nyear: 2026\n---\n\n# Alien\n\nSeen in a small cinema. Again.\n'
end
