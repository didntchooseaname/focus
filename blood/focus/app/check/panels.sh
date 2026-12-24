#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$vault/Modèles" "$FOCUS_CONFIG_DIR"
printf '# Journal\n\n#projet/alpha\n\n- [ ] Appeler\n- [x] Écrire\n' > "$vault/Journal.md"
printf '# {{title}}\n\n- [ ] Du modèle\n' > "$vault/Modèles/Jour.md"
printf '{"general": {"templates": "Modèles", "daily_folder": "Jours", "daily_template": "Modèles/Jour"}}' > "$FOCUS_CONFIG_DIR/focus.json"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 200 -s 20 accu -s 200 -k Return -s 400
type_in -M ctrl -k j -m ctrl -s 500
look tasks
type_in -k Home -k Down -k space -s 600
is "a task is checked from the list of all" Journal.md '# Journal\n\n#projet/alpha\n\n- [x] Appeler\n- [x] Écrire\n'
look task-done
ask 'show the tags'
type_in -s 20 projet -s 200 -k Down -k F2 -s 200 -M ctrl -k a -m ctrl -s 20 travail -s 100
look tag-name
type_in -k Return -s 800
is "a tag takes another name, with those under it" Journal.md '# Journal\n\n#travail/alpha\n\n- [x] Appeler\n- [x] Écrire\n'
look tag-renamed
ask 'add the note to the bookmarks'
ask 'show the bookmarks'
look bookmarks
ask "open today's note"
sleep 0.5
day=$(date +%F)
is "the note of today is made from its template" "Jours/$day.md" "# $day\n\n- [ ] Du modèle\n"
type_in -M ctrl -k End -m ctrl -s 20 'Suite.' -s 1500
ask 'show the calendar'
look calendar
type_in -k Left -k Return -s 700
there "a day of the calendar gets its note" "Jours/$(date -d yesterday +%F).md"
type_in -M ctrl -k k -m ctrl -s 200 -s 20 accu -s 200 -k Return -s 400 -M ctrl -k End -m ctrl -s 20 ' Un ajout.' -s 1500
ask 'show the versions'
look versions
type_in -k Return -s 900
is "a version takes the place of the note" Accueil.md '# Accueil\n\nVoir [[Alpha]].\n'
look version-restored
type_in -M ctrl -k End -m ctrl -s 20 ' Après.' -s 1500
is "the page goes on from the version" Accueil.md '# Accueil\n\nVoir [[Alpha]]. Après.\n'
end
