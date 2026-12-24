#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf '# Contacts\n\n[Appeler](zoommtg:join?confno=1)\n\n[Rien](javascript:alert)\n\n## Suite\n\nUn passage.\n' > "$vault/Contacts.md"
start "$vault"
open_note contacts
none() { [ ! -s "$run/opened" ]; }
exec 3> >("$pointer")
hand() { printf '%s\n' "$@" >&3; sleep 0.6; }
hand "move 219 136" "click left"
look address-question
holds "an address of another application is asked about first" none
type_in -k Return -s 700
holds "Enter opens nothing, since the button that stays has the keyboard" none
hand "click left"
type_in -k Tab -s 200 -k Return -s 900
has "it opens once the reader says so" 'zoommtg:join?confno=1' "$run/opened"
: > "$run/opened"
hand "move 219 163" "click left"
look address-script
holds "a script opens nothing" none
hand "move 500 500"
type_in -M ctrl -k End -m ctrl -s 200
ask 'extract' 900
look extract
type_in -k Return -s 1500
look extracted
has "a section goes to a note of its own" 'Un passage' "$vault/Suite.md"
has "and a link takes its place" '\[Suite\](Suite\.md)' "$vault/Contacts.md"
exec 3>&-
end
