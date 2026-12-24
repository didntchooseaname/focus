#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$vault/Taches"
for one in 'Affiche 3 todo' 'Budget 1 todo' 'Courrier 2 done'; do
    read -r name rank state <<< "$one"
    printf -- '---\nstate: %s\nrank: %s\ndone: false\n---\n\n# %s\n' "$state" "$rank" "$name" > "$vault/Taches/$name.md"
done
cat > "$vault/Suivi.base" <<'B'
# Kept by hand.
filters:
  and:
    - file.inFolder("Taches")
views:
  - type: table
    name: Tout
    order:
      - file.name
      - state
      - rank
      - done
  - type: cards
    name: Fiches
    order:
      - file.name
      - state
    image: note.image
B
cp "$vault/Suivi.base" "$run/before.base"
cp "${FOCUS_ASSETS:?}/../media/graph.png" "$vault/Taches/plan.png"
printf '# Accueil\n\nVoir [le suivi](Suivi.base).\n' > "$vault/Accueil.md"
start "$vault"
open_note accueil
grim "$run/note.png"
ask 'show the links of the note' 1200
type_in -k End -k Return -s 1500
turns "a base opens as a table" table note

type_in -k Home -k Right -s 200 -k Return -s 300 -M ctrl -k a -m ctrl -s 20 'doing' -s 100 -k Return
becomes "a cell is written in its note" Taches/Affiche.md '---\nstate: doing\nrank: 3\ndone: false\n---\n\n# Affiche\n'
look table-written
type_in -s 300 -M ctrl -k z -m ctrl
becomes "and taken back" Taches/Affiche.md '---\nstate: todo\nrank: 3\ndone: false\n---\n\n# Affiche\n'

grim -g '970,90 300x600' "$run/side-one.png"
type_in -k Down -s 700
grim -g '970,90 300x600' "$run/side-two.png"
look table-side
if cmp -s "$run/side-one.png" "$run/side-two.png"; then echo "FAILED: the side follows the rows of the table"; failed=1; else echo "ok: the side follows the rows of the table"; fi

grim "$run/table-back.png"
printf -- '---\nstate: ailleurs\nrank: 2\ndone: true\n---\n\n# Courrier\n' > "$vault/Taches/Courrier.md"
sleep 1.5
turns "what another program writes shows" table-elsewhere table-back

type_in -M ctrl -k f -m ctrl -s 300 -s 20 'budget' -s 900
turns "the rows can be filtered" table-filtered table-elsewhere
holds "looking writes nothing" cmp -s "$run/before.base" "$vault/Suivi.base"
type_in -k Escape -s 600
printf -- '---\nstate: todo\nrank: 1\ndone: false\nimage: "[[plan.png]]"\n---\n\n# Budget\n' > "$vault/Taches/Budget.md"
sleep 1
grim "$run/table-all.png"
"$pointer" <<P >/dev/null 2>&1
move 232 72
wait 200
click left
wait 1500
P
turns "the other view shows the notes as cards" table-cards table-all
type_in -k F12
stop
start "$vault"
sleep 0.5
look table-again
has "the view that showed is kept" '"table": *"Fiches"' "$FOCUS_CONFIG_DIR/vaults"/*.json
"$pointer" <<P >/dev/null 2>&1
move 195 72
wait 200
click left
wait 700
P
type_in -s 300 -k Down -k Right -s 200 -k F2 -s 200 -M ctrl -k a -m ctrl -s 20 'repris' -s 100 -k Return
becomes "the table is there again, and has the keyboard" Taches/Budget.md '---\nstate: repris\nrank: 1\ndone: false\nimage: "[[plan.png]]"\n---\n\n# Budget\n'

open_note courrier
ask 'new table of notes' 1500
there "a table is made for the notes of a folder" Taches/Taches.base
look table-new
says "with the properties that they have" '- rank' "$vault/Taches/Taches.base"
"$pointer" <<P >/dev/null 2>&1
move 441 562
wait 200
click left
wait 1500
P
gone "and taken back from its message" Taches/Taches.base
look table-undone
end
