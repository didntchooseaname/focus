#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf '# Beta\n\nB.\n' > "$vault/Beta.md"
written=''
back() { written+=$2; type_in -s 20 "$2" -s 300; has "$1" "D\\.$written" "$vault/Note.md"; }
walk() { local keys=(); for _ in $(seq "$1"); do keys+=(-k Tab -s 80); done; type_in "${keys[@]}"; }
printf '# Note\n\nD.' > "$vault/Note.md"
start "$vault"
open_note 'note'
type_in -M ctrl -k End -m ctrl -s 100
type_in -M shift -k F10 -m shift -s 400 -k Down -k Down -s 100
look page-menu
type_in -k Escape -s 300
back "Escape closes the menu of the page" a
type_in -M ctrl -k comma -m ctrl -s 600
walk 10
look settings-walked
type_in -k Escape -s 500
back "Escape closes the settings, however far Tab went" b
ask 'quick capture'
type_in -s 20 'Perdue' -s 200
look capture
type_in -k Escape -s 500
back "Escape closes the quick capture" c
if grep -rq Perdue "$vault"; then echo "FAILED: a line that was given up is written"; failed=1; else echo "ok: a line that was given up is not written"; fi
ask 'export the note'
walk 14
look export-walked
type_in -k Escape -s 500
back "Escape closes the card of the export, wherever Tab went" d
type_in -M ctrl -M shift -k e -m shift -m ctrl -s 500 -s 20 bet -s 200 -M shift -k F10 -m shift -s 400
look file-menu
type_in -k End -s 100 -k Home -s 100 -k Escape -s 300
there "a menu that is closed did nothing" Beta.md
type_in -k Delete -s 500 -k Tab -s 200 -k Return -s 600
there "Enter on the button that cancels keeps the file" Beta.md
type_in -k Delete -s 500 -k Return -s 900
soon test ! -e "$vault/Beta.md" || true
gone "Enter alone puts it in the trash" Beta.md
end
