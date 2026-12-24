#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
open_bus
python3 -I "$(dirname "$0")/provider.py" "$run/port" "$run/asked" &
provider=$!
trap 'chmod 755 "$vault/Notes" 2> /dev/null || true; kill "$provider" "${listener:-}" "${keyboard:-}" 2> /dev/null || true; cleanup' EXIT
heard=$run/heard
reads() { python3 -B "$(dirname "$0")/listener.py" "$run/bus" "$@"; }
reads listen > "$heard" 2>&1 &
listener=$!
shows() {
    local what=$1 line; shift
    reads tree > "$run/tree" 2>&1 || true
    for line in "$@"; do grep -q -- "$line" "$run/tree" || { echo "FAILED: $what: $line"; cat "$run/tree"; failed=1; return; }; done
    echo "ok: $what"
}
hears() { has "$1" "$2" "$heard"; : > "$heard"; }

mkdir -p "$vault/Notes"
printf '# Titre\n\nUn [[Alpha]] et **deux** mots.\n\n- un\n- [ ] faire\n\n| Nom | Prix |\n|---|---|\n| pain | 2 |\n\n```sh\nls\n```\n' > "$vault/Notes/Lecture.md"
printf '# عنوان\n\nمرحبا بالعالم.\n' > "$vault/Notes/عربي.md"
soon test -s "$run/port" || { echo "FAILED: there is no provider"; exit 1; }
mkdir -p "$FOCUS_CONFIG_DIR"
printf '{"ai": {"provider": "vllm", "provider_reviewed": true, "endpoints": [{"provider": "vllm", "base_url": "http://127.0.0.1:%s/v1", "model": "m"}]}}' "$(cat "$run/port")" > "$FOCUS_CONFIG_DIR/focus.json"
start "$vault"
wtype -s 100000 & keyboard=$!
hears "the window says that it is there" "^Activate"
open_note Lecture
hears "the caret is in the title of the note" "TextCaretMoved 0 <- heading '' letter '#' word '# ' line '# Titre'"
shows "the note has its blocks" "heading '' \[focused, level 1\] '# Titre'" "paragraph '' .*'Un Alpha et deux mots.'" "link 'Alpha'" "list item '' .*level 1, 1 of 2.* 'un'" "list item '' .*2 of 2.* 'faire'" \
    "table column header '' .*'Nom'" "table cell '' .*'pain'" "paragraph 'sh' .*'ls'"
shows "the panels have theirs" "page tab 'Files' \[selected, 1 of 5\]" "tree item 'Lecture' \[selected, level 2, 1 of 2\]" "tree item 'Projets.*\[collapsed, level 1" "radio button 'Live' \[checked"
type_in -k Down
hears "it is told of the paragraph that the caret goes to" "TextCaretMoved 0 <- paragraph .* line 'Un \[\[Alpha\]\] et"
type_in x
hears "of a letter that is typed" "TextChanged:insert 0 <- paragraph '' 'x'"
type_in -k BackSpace
hears "of one that is erased" "TextChanged:delete 0 <- paragraph '' 'x'"
type_in -M shift -k Right -k Right -m shift
hears "of what is selected" "TextSelectionChanged"
reads put 'Un [[Alpha' 3
hears "a reader moves the caret" "TextCaretMoved 3 <- paragraph"
reads press 'list item' faire
reads press button 'Settings'
hears "a button is pressed, and its card has the keyboard" "StateChanged:focused 1 <- page tab 'General'"
type_in -k Escape
type_in -M ctrl -k k -m ctrl
hears "the palette says the note that is chosen" "ActiveDescendantChanged 0 <- entry .* -> list item"
type_in -k Down
hears "and the next one" "ActiveDescendantChanged 1 <- entry .* -> list item"
type_in Aph -s 200 -k Left -s 300
hears "in a field too, it is told where the caret goes" "TextCaretMoved 2 <- entry .* letter 'h'"
reads write l 1
hears "and writes there" "TextChanged:insert 1 <- entry .* 'l'"
shows "what it wrote is searched" "entry .*'Alph'" "list item 'Alpha"
type_in -k Escape
type_in -M ctrl -M shift -k f -m shift -m ctrl -s 300 'Alpha'
hears "how much was found is said" "Announcement 1 <- .* results\? in"
open_note عربي
hears "a text read from the right is told in the order it is written" "TextCaretMoved 0 <- heading '' letter '#' word '# ' line '# عنوان'"
chmod 555 "$vault/Notes"
type_in x
hears "a note that the disk refuses is said at once" "Announcement 2 <- "
chmod 755 "$vault/Notes"
type_in -M ctrl -M shift -k a -m shift -m ctrl -s 500 -s 20 'Et le plan' -s 200 -k Return
hears "and the end of an answer once the rest is said" "Announcement 1 <- .*'The answer is there'"
type_in -M ctrl -M shift -k e -m shift -m ctrl -k F10 -s 300
holds "nothing else stands for the program" test "$(grep -c 'a program is there' "$heard")" -le 1
close
kill "$listener"
becomes "a task is ticked by a reader" Notes/Lecture.md '# Titre\n\nUn [[Alpha]] et **deux** mots.\n\n- un\n- [x] faire\n\n| Nom | Prix |\n|---|---|\n| pain | 2 |\n\n```sh\nls\n```\n'
exit $failed
