#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$vault/Modèles" "$FOCUS_CONFIG_DIR"
printf -- '---\nstatut: ouvert\n---\n# {{title}}\n\n- [ ] Du modèle\n' > "$vault/Modèles/Réunion.md"
printf '# {{title}}\n\n' > "$vault/Modèles/Jour.md"
printf '{"general": {"templates": "Modèles", "new_note_folder": "Notes", "daily_folder": "Jours", "daily_template": "Modèles/Jour", "capture_format": "- {{text}}"}}' > "$FOCUS_CONFIG_DIR/focus.json"
start "$vault"
ask 'new note from a template'
look templates
type_in -s 20 réun -s 200 -k Return -s 300
look template-name
type_in -s 20 'Lundi' -s 200 -k Return -s 900
is "a note starts with a template, and has its name in it" Notes/Lundi.md '---\nstatut: ouvert\n---\n# Lundi\n\n- [ ] Du modèle\n'
ask 'new note from a template'
type_in -s 20 'machine' -s 200 -k Return -s 300 -k Return -s 900
there "a template of Focus gives its name to the note" "Notes/Machine sheet.md"
ask 'new note from a template'
type_in -s 20 'réun' -s 200 -k Return -s 300 -s 20 'Lundi' -s 200 -k Return -s 900
is "the name of a note that is there gets a number, in the text too" "Notes/Lundi 2.md" '---\nstatut: ouvert\n---\n# Lundi 2\n\n- [ ] Du modèle\n'
type_in -M ctrl -k k -m ctrl -s 200 -s 20 accu -s 200 -k Return -s 400 -M ctrl -k End -m ctrl -k Return -k Return -s 20 '/template' -s 400
look template-list
type_in -k Return -s 400 -s 20 'réun' -s 200 -k Return -s 1500
is "a template goes where the caret is, its properties to the top" Accueil.md '---\nstatut: ouvert\n---\n# Accueil\n\nVoir [[Alpha]].\n\n# Accueil\n\n- [ ] Du modèle\n'
look template-put
ask 'quick capture'
look capture
type_in -s 20 'Rappeler demain' -s 250
look capture-line
type_in -k Return -s 900
day=$(date +%F)
is "a line that is captured begins the note of the day" "Jours/$day.md" "# $day\n\n- Rappeler demain\n"
look captured
ask 'quick capture'
type_in -s 20 'Encore' -s 250 -k Return -s 900
is "the next one goes under it" "Jours/$day.md" "# $day\n\n- Rappeler demain\n- Encore\n"
end
