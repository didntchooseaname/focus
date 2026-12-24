#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
media=${FOCUS_ASSETS:?}/../media
mkdir -p "$vault/images"
cp "$media/hero-dark.png" "$vault/images/a.png"
cp "$media/graph.png" "$vault/images/b.png"
cp "$media/banner-dark.svg" "$vault/images/c.svg"
printf '# Accueil\n\nVoir [la carte](images/a.png).\n' > "$vault/Accueil.md"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 accueil -s 300 -k Return -s 500
ask 'show the links of the note' 1200
type_in -k End -k Return -s 1200
grim "$run/picture.png"
look picture
type_in -k r
turns "the picture turns" picture-turned picture
type_in -k plus -k plus
turns "it can be seen larger" picture-larger picture-turned
type_in -k 0 -k Right -k Right -s 300
turns "the arrows go to the next one of the folder" picture-next picture-larger
type_in -k F12
stop
start "$vault"
look picture-again
ask 'orphan attachments' 1200
look orphan-picture
type_in -k Escape -s 300
end
