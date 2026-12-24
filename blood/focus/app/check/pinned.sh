#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
for name in A B C D; do printf '# %s\n\n' "$name" > "$vault/Note $name.md"; done
tabs() {
    python3 -I - "$FOCUS_DATA_DIR" "$FOCUS_CONFIG_DIR" <<'P'
import json, pathlib, sys
def groups(value):
    if isinstance(value, dict):
        if isinstance(value.get("tabs"), list): yield value["tabs"]
        for one in value.values(): yield from groups(one)
    elif isinstance(value, list):
        for one in value: yield from groups(one)
for folder in sys.argv[1:]:
    for file in sorted(pathlib.Path(folder).rglob("*.json")):
        for tabs in groups(json.loads(file.read_text())):
            if tabs: print(" ".join(tab["path"].removeprefix("Note ").removesuffix(".md") + ("*" if tab.get("pinned") else "") for tab in tabs)); sys.exit()
P
}
kept() { local said; said=$(tabs); if [ "$said" = "$2" ]; then echo "ok: $1"; else echo "FAILED: $1: $said"; failed=1; fi; }
start "$vault"
for name in a b c d; do open_beside "note $name"; done
type_in -M ctrl -k 2 -m ctrl -s 300
ask 'pin or unpin'
look pinned
close
kept "the tabs are kept, with the one that is pinned" "A B* C D"
start "$vault"
type_in -M ctrl -k 4 -m ctrl -s 400
ask 'close the other tabs'
close
kept "the others close, but the one that is pinned" "B* D"
start "$vault"
type_in -M ctrl -k 1 -m ctrl -s 300 -M ctrl -k w -m ctrl -s 300
close
kept "a tab that is pinned is let go of first" "B D"
start "$vault"
type_in -M ctrl -k 1 -m ctrl -s 300 -M ctrl -k w -m ctrl -s 300
close
kept "then it closes" "D"
end
