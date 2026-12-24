#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
open_bus
echo 1 > "$run/scheme"
mkdir -p "$run/from"
printf 'Un plan.\n' > "$run/from/plan.txt"
printf 'Un devis.\n' > "$run/from/devis.txt"
printf '%s\n' "$run/from/plan.txt" "$run/from/devis.txt" > "$run/chosen"
python3 "$(dirname "$0")/portal.py" "$run/bus" "$run/scheme" "$run/asked" "$run/chosen" &
portal=$!
trap 'kill "$portal" 2> /dev/null || true; cleanup' EXIT
start "$vault"
open_note alpha
at_end " Suite."
type_in -k Return -s 100 -k Return -s 300
ask 'attach files' 1500
look files-chosen
says "the first file that was chosen is linked in the note" 'plan.txt' "$vault/Projets/Alpha.md"
says "and the second" 'devis.txt' "$vault/Projets/Alpha.md"
copied() { [ "$(find "$vault" -name 'plan.txt' -o -name 'devis.txt' | wc -l)" = 2 ]; }
holds "both are in the vault" copied
: > "$run/chosen"
cp "$vault/Projets/Alpha.md" "$run/before.md"
ask 'attach files' 1500
holds "who chooses nothing changes nothing" cmp -s "$run/before.md" "$vault/Projets/Alpha.md"
end
