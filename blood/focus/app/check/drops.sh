#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
other=${FOCUS_CHECK_OTHER:-}
[ -n "$other" ] || { echo "not tried: FOCUS_CHECK_OTHER is not set"; exit 0; }
media=${FOCUS_ASSETS:?}/../media
mkdir -p "$run/ailleurs"
cp "$media/graph.png" "$run/ailleurs/Carte.png"
printf '# Venu\n' > "$run/ailleurs/Venu.md"
alpha=$vault/Projets/Alpha.md
for wish in 'floating enable' 'resize set 200 120' 'move position 1060 600'; do swaymsg -s "$ipc" "for_window [app_id=\"other\"] $wish" > /dev/null; done
drag() {
    local name=$1; shift
    "$other" drag text/uri-list "file://$run/ailleurs/$name"$'\r\n' > "$run/dragged" & local source=$!
    sleep 0.7
    { echo 'move 725 482'; echo 'wait 100'; echo press; echo 'wait 100'; echo 'move 700 440'
      while [ $# -gt 0 ]; do echo 'wait 100'; echo "move $(($1 * 800 / 1280)) $(($2 * 600 / 820))"; shift 2; done
      echo 'wait 400'; [ -z "${over:-}" ] || echo 'wait 1200'; echo release; echo 'wait 400'; } | "$pointer" & local hand=$!
    [ -z "${over:-}" ] || { sleep 1.4; look "$over"; }
    wait "$hand"; kill "$source" 2> /dev/null || true; wait "$source" 2> /dev/null || true
}
start "$vault"
open_note alpha
over=drop-in-note drag Carte.png 500 300 700 186
has "a picture is dropped where the pointer is" '^Un\.!\[\](assets/Alpha/alpha-alpha-01\.png)$' "$alpha"
look dropped-in-note
drag Venu.md 500 300 305 150
has "one that is dropped on the mark of a heading leaves it one" '^# \[Venu\.md\](assets/Alpha/Venu\.md)Alpha$' "$alpha"
over=drop-on-folder drag Venu.md 100 250 100 134
soon test -e "$vault/Projets/Venu.md" || true
there "a file is dropped on a folder of the tree" "Projets/Venu.md"
look dropped-on-folder
end
