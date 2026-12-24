#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
python3 -I "$(dirname "$0")/provider.py" "$run/port" "$run/asked" &
provider=$!
trap 'kill $provider 2>/dev/null || true; cleanup' EXIT
for _ in $(seq 100); do [ -s "$run/port" ] && break; sleep 0.05; done
mkdir -p "$FOCUS_CONFIG_DIR"
printf '{"ai": {"provider": "vllm", "provider_reviewed": true, "endpoints": [{"provider": "vllm", "base_url": "http://127.0.0.1:%s/v1", "model": "m"}]}}' "$(cat "$run/port")" > "$FOCUS_CONFIG_DIR/focus.json"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 200 -s 20 accu -s 200 -k Return -s 400
type_in -M ctrl -M shift -k a -m shift -m ctrl -s 500
look assistant
type_in -s 20 'Où est le plan ?' -s 200 -k Return -s 1500
look assistant-answer
says "a question goes with the note that shows" 'Voir \[\[Alpha' "$run/asked"
type_in -s 20 'Et crée une note' -s 200 -k Return -s 1500
look assistant-asks
gone "nothing is written before the reader allows it" "Idée.md"
type_in -M shift -k Tab -m shift -s 200
look assistant-choice
type_in -k Return -s 1500
is "a note that is allowed is made" "Idée.md" '# Idée\n\nDu modèle.\n'
look assistant-made
type_in -M ctrl -M shift -k a -m shift -m ctrl -s 300 -s 20 'ajoute une ligne' -s 200 -k Return -s 1500 -M shift -k Tab -m shift -s 200 -k Return -s 1800
is "a line is put in the note that shows" Accueil.md '# Accueil\n\nVoir [[Alpha]].\nDu modèle.\n'
look assistant-put
end
