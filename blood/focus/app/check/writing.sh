#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 200 -s 20 accu -s 200 -k Return -s 400 -M ctrl -k End -m ctrl -s 50 -k Return -k Return -s 20 /task -s 300
look inserting
type_in -k Return -s 200 -s 20 'Lire [[alp' -s 300
look linking
type_in -k Return -s 200 -k Return -k Return -s 20 '```py' -s 300 -k Return -s 200 -s 20 'print' -s 100 -k Down -s 20 -k Return '/mot' -s 200 -k Escape -s 100
look helped
type_in -M ctrl -M shift -k Left -m shift -m ctrl -s 50 -M shift -k F10 -m shift -s 300
look menu
type_in -s 20 m -k Return -s 200 -M alt -k Up -m alt -s 200
look carried
type_in -M ctrl -k h -m ctrl -s 200 -s 20 terme -s 200
look finding
type_in -M ctrl -k Return -m ctrl -s 200 -k Tab -s 50 -k Escape -s 200
look found
type_in -k F12
stop
is "a task, a link and a block of code are written from their lists" Accueil.md '# Accueil\n\nVoir [[Alpha]].\n\n- [ ] Lire [Alpha](Projets/Alpha.md)\n\n/**terme**\n\n```python\nprint\n```'

printf -- '- un\n- deux\n\n> cite\n\nfin\n' > "$vault/Blocs.md"
start
type_in -M ctrl -k k -m ctrl -s 200 -s 20 bloc -s 300 -k Return -s 400 -M ctrl -k Home -m ctrl -s 50 -k End -k Return -k Tab -s 20 bis -s 200
look nested
type_in -k Down -k Down -s 50 -M shift -k F10 -m shift -s 300 -s 20 cc -s 100 -k Return -s 300
look kinds
type_in -s 20 t -s 100 -k Return -s 200
look callout
type_in -M ctrl -k End -m ctrl -s 50 -k Return -s 20 /table -s 300 -k Return -s 200 -s 20 a -k Tab b -k Tab c -k Tab d -s 100
type_in -M shift -k F10 -m shift -s 300 -s 20 iiii -s 100
look table-menu
type_in -k Return -s 200 -s 20 e -k Tab f -s 50 -M alt -k Up -m alt -s 200
look table
type_in -M ctrl -M shift -k m -m shift -m ctrl -s 200
look source
type_in -k F12
stop
is "a list, a callout and a table are written with the keyboard" Blocs.md '- un\n  - bis\n- deux\n\n> [!tip]\n> cite\n\nfin\n\n| a | b |  |\n| --- | --- | --- |\n| f |  |  |\n| c | d | e |\n'

printf '# Listes\n\nfin' > "$vault/Listes.md"
cp "$FOCUS_ASSETS/icons/focus.png" "$vault/logo.png" 2>/dev/null || printf 'GIF89a' > "$vault/logo.gif"
start
type_in -M ctrl -k k -m ctrl -s 200 -s 20 listes -s 300 -k Return -s 400 -M ctrl -k End -m ctrl -s 50 -s 20 ' [[alpha#pl' -s 400
look heading-linked
type_in -k Return -s 200 -s 20 ' [[#li' -s 300 -k Return -s 200 -s 20 ' [[Pas encore' -s 300
look new-linked
type_in -k Return -s 200 -s 20 ' ![[logo' -s 400
look file-shown
type_in -k Return -s 200 -k Return -k Return -s 50 -s 20 '> [!warn' -s 300
look callout-kinds
type_in -k Return -s 100 -s 20 'Attention' -s 200
type_in -k F12
stop
is "a heading, a new note, a file and a callout are chosen from the lists" Listes.md "# Listes\n\nfin [Plan](Projets/Alpha.md#Plan) [Listes](#Listes) [Pas encore](Pas%%20encore.md) ![]($(cd "$vault" && ls logo.*))\n\n> [!warning] Attention"
cat "$run/out"
exit $failed
