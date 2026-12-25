#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 200 -s 20 alph -s 200
look palette
type_in -k Return -s 400 -M ctrl -k End -m ctrl -s 50 -s 20 ' Trois.' -s 200
look written
sleep 1.5
is "a note found in the palette is written in and saved" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Trois.\n'

type_in -s 20 ' Quatre.'
printf '# Alpha\n\nUn bis.\n\n## Plan\n\nDeux. Trois.\n' > "$vault/Projets/Alpha.md"
sleep 2.5
is "changes made in different places are both kept" Projets/Alpha.md '# Alpha\n\nUn bis.\n\n## Plan\n\nDeux. Trois. Quatre.\n'

type_in -s 20 ' Cinq.'
printf '# Alpha\n\nUn bis.\n\n## Plan\n\nDeux. Trois. Quatre. Autre.\n' > "$vault/Projets/Alpha.md"
sleep 2.5
look conflict
is "a text that cannot be merged is not written over" Projets/Alpha.md '# Alpha\n\nUn bis.\n\n## Plan\n\nDeux. Trois. Quatre. Autre.\n'

swaymsg -s "$ipc" kill > /dev/null; sleep 0.8
kill -0 "$app" 2>/dev/null && echo "ok: a choice that waits keeps the window open" || { echo "FAILED: closed without a choice"; failed=1; }
"$pointer" <<'P'
move 449 72
wait 200
click left
wait 200
P
sleep 1.5
look chosen
is "the text that the reader keeps is saved" Projets/Alpha.md '# Alpha\n\nUn bis.\n\n## Plan\n\nDeux. Trois. Quatre. Cinq.\n'

type_in -s 20 ' Six.'
printf '# Alpha\n\nUn bis.\n\n## Plan\n\nDeux. Trois. Quatre. Cinq. Encore.\n' > "$vault/Projets/Alpha.md"
sleep 2.5
"$pointer" <<'P'
move 520 72
wait 200
click left
wait 200
P
sleep 1.5
look both
is "the note has the text of the other program" Projets/Alpha.md '# Alpha\n\nUn bis.\n\n## Plan\n\nDeux. Trois. Quatre. Cinq. Encore.\n'
says "and a copy has that of the reader" 'Cinq\. Six\.' "$(ls "$vault"/Projets/Alpha\ \(*.md 2> /dev/null | head -1)"
printf '# Alpha\n\nUn bis.\n\n## Plan\n\nDeux. Trois. Quatre. Cinq.\n' > "$vault/Projets/Alpha.md"
rm -f "$vault"/Projets/Alpha\ \(*.md
sleep 1.5

type_in -M ctrl -M shift -k f -m shift -m ctrl -s 200 -s 20 trios -s 1000
look misspelt
type_in -k Return -s 400
look search
type_in -k Down -k Down -s 50 -k Return -s 400 -s 20 'Bref. '
sleep 1.5
is "a word mistyped in the panel is mended, and its line is written in where it was" Projets/Alpha.md '# Alpha\n\nUn bis.\n\n## Plan\n\nBref. Deux. Trois. Quatre. Cinq.\n'
end
