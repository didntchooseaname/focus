#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 200 -s 20 alph -s 200 -k Return -s 400
type_in -M ctrl -k n -m ctrl -s 500
look naming
type_in -s 20 'Idée' -k Return -s 500
there "a new note takes the name that is typed" Projets/Idée.md
type_in -M ctrl -M shift -k e -m shift -m ctrl -s 200 -s 20 alp -s 100 -k F2 -s 200 -s 20 Beta -k Return -s 800
look renamed
there "a note is renamed from the panel" Projets/Beta.md
is "the links to it follow" Accueil.md '# Accueil\n\nVoir [[Beta]].\n'
type_in -M ctrl -k m -m ctrl -s 300
look folders
type_in -k Return -s 800
there "a note is moved to the folder that is chosen" Beta.md
type_in -M ctrl -M shift -k e -m shift -m ctrl -s 1100 -s 20 idé -k Delete -s 300
look trash
type_in -k Escape -s 200
there "Escape keeps the file" Projets/Idée.md
type_in -k Delete -s 200 -k Return -s 600
gone "Enter puts it in the trash" Projets/Idée.md

type_in -M ctrl -k k -m ctrl -s 200 -s 20 /voir -s 300
look lines
type_in -k Return -s 400 -M ctrl -k End -m ctrl -s 50 -s 20 ' Fin.' -k F12
stop
is "closing saves what was just written" Accueil.md '# Accueil\n\nVoir [[Beta]]. Fin.\n'

start
look again
type_in -M ctrl -k equal -m ctrl -s 300 -M ctrl -k End -m ctrl -s 50 -s 20 ' Suite.' -s 200
look larger
type_in -k F12
stop
is "the last vault opens again, on the same note" Accueil.md '# Accueil\n\nVoir [[Beta]]. Fin. Suite.\n'
says "the size of the interface is kept" '"ui_scale[^:]*": *110' "$FOCUS_CONFIG_DIR/focus.json"
cat "$run/out"
exit $failed
