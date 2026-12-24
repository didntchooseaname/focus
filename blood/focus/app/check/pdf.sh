#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
open_bus
trap 'kill "${listener:-}" 2> /dev/null || true; cleanup' EXIT
reads() { python3 -B "$(dirname "$0")/listener.py" "$run/bus" "$@"; }
reads listen > "$run/heard" 2>&1 &
listener=$!
tells() { reads tree > "$run/tree" 2>&1 && grep -q -- "$1" "$run/tree"; }
shows() { if soon tells "$2"; then echo "ok: $1"; else echo "FAILED: $1: $2"; grep "Page\|document\|label\|entry" "$run/tree"; failed=1; fi; }
press_at() { printf 'move %d %d\nwait 200\nclick left\nwait 600\n' $(($1 * 800 / 1280)) $(($2 * 600 / 820)) | "$pointer"; }

mkdir -p "$vault/files" "$FOCUS_CONFIG_DIR"
python3 -B "$(dirname "$0")/paper.py" "$vault/files/Plan.pdf" 12 Sheet
printf 'not a document' > "$vault/files/Broken.pdf"
printf '# Accueil\n\n[[Plan.pdf#page=3]]\n\n![[Plan.pdf]]\n' > "$vault/Accueil.md"
printf '{"appearance":{"theme":"light"}}' > "$FOCUS_CONFIG_DIR/focus.json"
start "$vault"
open_note accueil
look pdf-embed
press_at 390 186
shows "a link of a note opens the document at its page" 'Page 3 of 12'
look pdf-light
type_in n -s 300
shows "a letter goes to the next page" 'Page 4 of 12'
type_in -k Home -s 300
shows "a key goes to the start" 'Page 1 of 12'
type_in nn -s 400
type_in -M ctrl -k f -m ctrl -s 300 -s 20 needle -s 800
shows "words are looked for in all the pages" '2 of 4'
look pdf-find
type_in -k Return -s 500
shows "the next ones are three pages below" 'Page 7 of 12'
type_in -k Escape -s 300
type_in -M ctrl -k a -k c -m ctrl -s 400
wl-paste -n > "$run/copied" 2> /dev/null || true
says "the words of a page are copied" 'Line 7 of page 7, with some words to read and to find.' "$run/copied"
look pdf-chosen
ask 'go to page' 300
type_in 11 -s 300 -k Return -s 500
shows "the palette goes to a page" 'Page 11 of 12'
type_in -M ctrl -M shift -k p -m shift -m ctrl -s 200 -k BackSpace -s 20 '@chapter 2' -s 400 -k Return -s 600
shows "and to a line of the outline" 'Page 5 of 12'
ask 'show the outline' 900
shows "the outline is beside it" "Chapter 3"
look pdf-outline
type_in -k End -k Return -s 600
shows "and leads to its pages" 'Page 9 of 12'
type_in 0 -s 500
look pdf-page
type_in 2 -k Home -s 500
type_in -M ctrl -M alt -k b -m alt -m ctrl -s 400
grim "$run/before.png"
type_in + -s 300
turns "the pages can be seen larger" pdf-larger before
type_in 2 -s 300
open_beside Broken.pdf
shows "one that is damaged says so" 'cannot be read'
look pdf-broken
type_in -M ctrl -k w -m ctrl -s 400
python3 -B "$(dirname "$0")/paper.py" "$vault/files/Plan.pdf" 7 Leaf
shows "a document that is written again is read again" 'Page 1 of 7'
type_in nn -s 400
close
printf '{"appearance":{"theme":"dark"},"general":{"language":"ar"}}' > "$FOCUS_CONFIG_DIR/focus.json"
start "$vault"
look pdf-arabic
type_in -k F12
stop
says "the page is kept" '"caret": *3' "$FOCUS_CONFIG_DIR"/vaults/*.json
printf '{"appearance":{"theme":"dark"}}' > "$FOCUS_CONFIG_DIR/focus.json"
start "$vault"
shows "and is there at the next start" 'Page 3 of 7'
look pdf-dark
ask 'open with the system' 600
has "the program of the desktop still opens it" 'files/Plan.pdf' "$run/opened"
end
