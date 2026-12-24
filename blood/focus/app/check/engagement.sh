#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$FOCUS_CONFIG_DIR" "$run/docs" "$run/from"
export XDG_CONFIG_HOME=$run/xdg; mkdir -p "$XDG_CONFIG_HOME"
printf 'XDG_DOCUMENTS_DIR="%s"\n' "$run/docs" > "$XDG_CONFIG_HOME/user-dirs.dirs"
printf '{"ops": {"enabled": true}}' > "$FOCUS_CONFIG_DIR/focus.json"
printf '# Venue\n\nDe loin.\n' > "$run/from/Venue.md"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 accu -s 300 -k Return -s 500
ask 'new engagement'
look engagement-new
type_in -s 20 Acme -s 200 -k Return -s 1500
there "an engagement is made from its dialog" Engagements/Acme/README.md
look engagement-overview
type_in -M ctrl -M shift -k j -m shift -m ctrl -s 400 -s 20 'Premier scan' -s 200 -k Return -s 1200
says "an entry goes in the journal" 'Premier scan' "$vault/Engagements/Acme/Journal.md"
ask 'show the journal'
look engagement-journal
ask 'show the hosts'
look engagement-hosts
type_in -M ctrl -k k -m ctrl -s 300 -s 20 alpha -s 300 -k Return -s 700
ask 'export the note'
look export-card
type_in -k Return -s 1500
look export-done
if [ -f "$run/docs/Alpha.html" ]; then echo "ok: a note leaves as a page"; else echo "FAILED: a note leaves as a page"; ls -R "$run/docs"; failed=1; fi
type_in -k Escape -s 300
ask 'import'
type_in -s 20 "$run/from/Venue.md" -s 200 -k Return -s 1000
look import-card
type_in -k Return -s 1500
look import-done
there "a file comes into the vault" Venue.md
type_in -k Escape -s 300 -k F12
stop
start "$vault"
look engagement-again
end
