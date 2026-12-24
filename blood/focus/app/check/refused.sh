#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
folder="$vault/Projets"
trap 'chmod 755 "$folder"; cleanup' EXIT
running() { kill -0 "$app" 2> /dev/null; }
over() { ! running; }
start "$vault"
open_note alpha
chmod 555 "$folder"
at_end ' Trois.'
sleep 2
look refused
if grep -q Trois "$folder/Alpha.md"; then echo "FAILED: the folder is not shut (is this root?)"; failed=1; fi
chmod 755 "$folder"
for _ in $(seq 15); do grep -q Trois "$folder/Alpha.md" && break; sleep 1; done
says "what was refused is written once the folder can be" 'Trois\.' "$folder/Alpha.md"
chmod 555 "$folder"
at_end ' Quatre.'
sleep 1.5
type_in -M ctrl -k q -m ctrl -s 800
look refused-leaving
holds "the window stays when a note cannot be saved" running
type_in -k Escape -s 500
holds "and after the reader said so" running
type_in -M ctrl -k q -m ctrl -s 800 -k Return
soon over || true
holds "it closes once the text is with the versions" over
chmod 755 "$folder"
if grep -rlq 'Quatre' "$FOCUS_DATA_DIR" 2> /dev/null; then echo "ok: the versions have the text"; else echo "FAILED: the versions do not have the text"; failed=1; fi
stop
cat "$run/out"; exit $failed
