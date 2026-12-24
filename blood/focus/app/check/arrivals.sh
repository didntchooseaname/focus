#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
media=${FOCUS_ASSETS:?}/../media
mkdir -p "$run/ailleurs"
cp "$media/graph.png" "$run/ailleurs/Une carte.png"
printf '# Venu\n' > "$run/ailleurs/Venu.md"
alpha=$vault/Projets/Alpha.md
offer() { wl-copy -t "$1" > /dev/null 2>&1; sleep 0.2; }
paste() { type_in -M ctrl -k v -m ctrl -s 1500; }
start "$vault"
open_note alpha
type_in -M ctrl -k End -m ctrl -k Return -k Return

offer image/png < "$media/graph.png"
paste
type_in " Une image."
has "a picture is pasted, and what follows comes after it" '^!\[\](assets/Alpha/alpha-plan-01\.png) Une image\.$' "$alpha"
kept=$(find "$vault" -name '*.png')
holds "the vault has it" cmp -s "$media/graph.png" "$kept"
look pasted-picture
type_in -k Home -M shift -k Right -m shift -s 200 -M shift -k F10 -m shift -s 400
look picture-menu
type_in "Copy the i" -s 200 -k Return -s 800
wl-paste -t image/png > "$run/copied.png" 2> /dev/null || true
holds "a picture of a note is copied" test "$(head -c 8 "$run/copied.png" | od -An -tx1 | tr -d ' \n')" = 89504e470d0a1a0a
type_in -M ctrl -k End -m ctrl

type_in -k Return -k Return
printf 'file://%s\r\n' "$run/ailleurs/Une%20carte.png" "$run/ailleurs/Venu.md" | offer text/uri-list
paste
type_in " Deux fichiers."
has "files are pasted with a link for each" '^\[Venu\.md\](assets/Alpha/Venu\.md) Deux fichiers\.$' "$alpha"
holds "the same picture is there once" test "$(find "$vault" -name '*.png' | wc -l)" = 1

type_in -k Return -k Return
printf 'Des mots.' | offer text/plain
paste
has "words are pasted as words" '^Des mots\.$' "$alpha"

type_in -k Return -k Return
printf '<p>Voir <a href="https://a.example/plan">le <b>plan</b></a>.</p><ul><li>un</li><li>deux</li></ul><script>non()</script>' | offer text/html
paste
has "a page of a browser is pasted with its links" 'Voir .*le.*plan.*(https://a\.example/plan)' "$alpha"
has "and with its lists" '^- deux' "$alpha"
holds "without its scripts" test "$(grep -c 'non()' "$alpha")" = 0

printf 'file://%s\r\n' "$run/ailleurs" | offer text/uri-list
type_in -M ctrl -M shift -k e -m shift -m ctrl -s 400 -k Home -s 200
paste
there "a folder is pasted in the tree" "Projets/ailleurs/Venu.md"
type_in -M ctrl -k c -m ctrl -s 500
wl-paste -t text/uri-list > "$run/copied" 2> /dev/null || true
says "a file of the tree is copied for the others" "^file://$vault/Projets" "$run/copied"
look pasted-files
end
