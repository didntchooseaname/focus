#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir "$run/autre"; printf '# Autre\n\nIci.\n' > "$run/autre/Autre.md"
start "$run/autre"
type_in -k F12
stop
start "$vault"
type_in -M ctrl -k k -m ctrl -s 200 -s 20 accu -s 200 -k Return -s 400
type_in -M ctrl -k comma -m ctrl -s 500
look settings
type_in -k Down -s 300
look appearance
type_in -k Escape -s 200 -k F1 -s 500
look shortcuts
type_in -M ctrl -k f -m ctrl -s 200 -s 20 theme -s 400
look settings-found
type_in -k Escape -s 100 -k Escape -s 300 -M ctrl -k End -m ctrl -s 50 -s 20 ' Ailleurs.' -s 100
look settings-closed
type_in -M ctrl -k comma -m ctrl -s 500
printf 'move 400 334\nwait 200\nclick left\nwait 200\n' | "$pointer"
sleep 1
look other-vault
says "what was just written is saved before another vault opens" ' Ailleurs\.' "$vault/Accueil.md"
vault=$run/autre
type_in -M ctrl -k k -m ctrl -s 200 -s 20 autr -s 200 -k Return -s 400 -M ctrl -k End -m ctrl -s 50 -s 20 ' Encore.' -s 200
sleep 1.5
is "the other vault is written in" Autre.md '# Autre\n\nIci. Encore.\n'
type_in -k F1 -s 500 -M ctrl -k f -m ctrl -s 200 -s 20 'pin or' -s 400
look shortcut-found
type_in -k F12
stop
mv "$run/autre" "$run/ailleurs"
start
look no-vault
type_in -k Tab -k Tab -k Return -s 800
look vault-again
type_in -M ctrl -k k -m ctrl -s 200 -s 20 accu -s 200 -k Return -s 400 -M ctrl -k End -m ctrl -s 50 -s 20 ' Retour.' -k F12
stop
vault=$run/vault
says "a vault opened lately opens with the keyboard" ' Retour\.' "$vault/Accueil.md"
cat "$run/out"
exit $failed
