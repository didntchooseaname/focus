#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
there() { git -C "$run/there" -c user.name=there -c user.email=there@test.invalid "$@"; }
git init -q --bare -b main "$run/server.git"
start "$vault"
type_in -k F12
stop
own=$(ls "$FOCUS_CONFIG_DIR"/vaults/*.json)
python3 - "$own" "$run/server.git" <<'P'
import json, sys
kept = json.load(open(sys.argv[1]))
kept["sync"] = {"enabled": True, "service": "other", "repository": sys.argv[2], "branch": "main", "device": "check"}
json.dump(kept, open(sys.argv[1], "w"))
P
start "$vault"
sleep 2
look in-step
git clone -q "$run/server.git" "$run/there"
if [ -e "$run/there/Projets/Alpha.md" ]; then echo "ok: the notes are sent when the vault opens"; else echo "FAILED: the notes are sent when the vault opens"; cat "$own"; failed=1; fi
printf '# Accueil\n\nVoir [[Alpha]].\n\nDe loin.\n' > "$run/there/Accueil.md"
there commit -q -a -m there; there push -q origin main
type_in -M ctrl -k k -m ctrl -s 200 -s 20 accu -s 200 -k Return -s 400 -M ctrl -k Home -m ctrl -k End -s 20 ' bis' -s 100
type_in -M ctrl -M shift -k p -m shift -m ctrl -s 200 -s 20 'sync the vault' -s 200 -k Return -s 2500
look synced
is "what is written here and there meets in the note" Accueil.md '# Accueil bis\n\nVoir [[Alpha]].\n\nDe loin.\n'
there pull -q origin main
if grep -q '^# Accueil bis$' "$run/there/Accueil.md"; then echo "ok: what was just written is saved before it is sent"; else echo "FAILED: what was just written is saved before it is sent"; cat "$run/there/Accueil.md"; failed=1; fi
printf 'move 712 592\nwait 200\nclick left\nwait 300\n' | "$pointer"
look sync-card
end
