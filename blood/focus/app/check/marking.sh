#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$FOCUS_CONFIG_DIR"
wants() { printf '{"general":{"language":"%s"},"appearance":{"theme":"%s"},"editor":{"selection_bar":%s}}' "$1" "$2" "$3" > "$FOCUS_CONFIG_DIR/focus.json"; }
note() { printf '# Barre\n\nUn deux trois.\n\nQuatre cinq six.\n\n```\ncode\n```\n' > "$vault/Barre.md"; }
exec 3> >("$pointer")
hand() { printf '%s\n' "$@" >&3; sleep 0.5; }
twice() { hand "move $1 $2" "click left" "click left"; sleep 0.4; }
note
wants en dark true
start "$vault"
open_note barre
grim "$run/marking-none.png"; look marking-none
twice 212 136
turns "a bar comes over what is selected" marking-bar marking-none
type_in -M ctrl -M shift -k s -m shift -m ctrl -s 300
turns "the keys go in it" marking-keys marking-bar
type_in -k Right -s 200 -k Return -s 300
look marking-strong
becomes "Enter puts the mark around the words" Barre.md '# Barre\n\n**Un** deux trois.\n\nQuatre cinq six.\n\n```\ncode\n```\n'
type_in -k Return -s 300
becomes "and takes it away" Barre.md '# Barre\n\nUn deux trois.\n\nQuatre cinq six.\n\n```\ncode\n```\n'
type_in -k Home -s 200 -k Return -s 400
look marking-kinds
type_in -k Down -k Return -s 400
look marking-heading
becomes "a kind is given to the block" Barre.md '# Barre\n\n# Un deux trois.\n\nQuatre cinq six.\n\n```\ncode\n```\n'
type_in -M ctrl -k z -m ctrl -s 400
becomes "and one undo takes it back" Barre.md '# Barre\n\nUn deux trois.\n\nQuatre cinq six.\n\n```\ncode\n```\n'
hand "move 400 500" "click left"
twice 212 136
grim "$run/marking-again.png"
type_in -k Escape -s 300
turns "Escape sends it away" marking-away marking-again
hand "move 400 500" "click left"
twice 212 136
hand "move 234 107" "click left"
becomes "a press on a button puts the mark" Barre.md '# Barre\n\n*Un* deux trois.\n\nQuatre cinq six.\n\n```\ncode\n```\n'
look marking-pressed
type_in -M ctrl -k z -m ctrl -s 400
hand "move 400 500" "click left"
twice 212 136
type_in -s 20 'Une' -s 300
look marking-typed
becomes "what is typed takes the place of the words" Barre.md '# Barre\n\nUne deux trois.\n\nQuatre cinq six.\n\n```\ncode\n```\n'
close
note
wants en light true
start "$vault"
open_note barre
twice 212 136
look marking-light
close
wants ar dark true
printf '# شريط\n\nكلمة ثانية ثالثة.\n' > "$vault/Barre.md"
start "$vault"
open_note barre
type_in -M ctrl -k End -m ctrl -s 200 -M shift -k Home -m shift -s 500
look marking-arabic
type_in -M ctrl -M shift -k s -m shift -m ctrl -s 300 -k Left -s 300
look marking-arabic-keys
close
note
wants en dark false
start "$vault"
open_note barre
grim "$run/marking-off-before.png"
twice 212 136
look marking-off
exec 3>&-
end
