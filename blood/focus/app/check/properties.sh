#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf -- '---\nstatus: closed\nauthor: "[[Alpha]]"\n---\n\n# Autre\n' > "$vault/Autre.md"
printf -- '---\ntitle: Le plan  # kept\nstatus: open\ntags:\n  - un\n  - deux\nauthor: "[[Accueil]]"\ncost: 12\ndue: 2026-12-30\ndone: false\n---\n\n# Plan\n\nLe texte.\n' > "$vault/Plan.md"
said() { printf -- "---\ntitle: Le plan  # kept\nstatus: $1\ntags:\n  - un\n  - deux\nauthor: \"[[Accueil]]\"\ncost: $2\ndue: $3\ndone: $4\n---\n\n# Plan\n\nLe texte.\n"; }
start "$vault"
open_note plan
sleep 1
look properties
type_in -M ctrl -k Home -m ctrl -s 100 -k Up -s 200 -k space
becomes "a box is turned" Plan.md "$(said open 12 2026-12-30 true)\n"
type_in -k Up -s 100 -k Return -s 300 -k Down -s 300
[ -z "$pictures" ] || grim "$pictures/properties-day.png"
type_in -k Return -s 200
becomes "a day is chosen with the arrows" Plan.md "$(said open 12 2026-12-31 true)\n"
type_in -k Home -s 100 -k Down -s 100 -k Return -s 200 -M ctrl -k a -m ctrl -s 20 'clo' -s 400
look properties-offers
type_in -k Down -k Return -s 200
becomes "a value of another note is offered" Plan.md "$(said closed 12 2026-12-31 true)\n"
type_in -M ctrl -k z -m ctrl -s 200
becomes "and taken back" Plan.md "$(said open 12 2026-12-31 true)\n"
type_in -k Escape -s 200 -s 20 'Et ' -s 200
soon grep -q '^Et ' "$vault/Plan.md" || true
says "Escape gives the text back" '^Et ' "$vault/Plan.md"
end
