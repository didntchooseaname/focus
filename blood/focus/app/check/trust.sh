#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$vault/.obsidian/plugins/dataview" "$FOCUS_CONFIG_DIR"
printf '{"id": "dataview", "name": "Dataview"}' > "$vault/.obsidian/plugins/dataview/manifest.json"
ln -s /etc "$vault/Ailleurs"
start "$vault"
look trust
type_in -k Return -s 1500
if grep -q '"trusted"[^]]*vault' "$FOCUS_CONFIG_DIR/focus.json"; then echo "FAILED: Enter keeps the vault restricted"; failed=1; else echo "ok: Enter keeps the vault restricted"; fi
look restricted
type_in -k F12
stop
start "$vault"
look trust-known
printf 'move 707 592\nwait 300\nclick left\nwait 300\n' | "$pointer"
sleep 0.5
look trust-again
type_in -k Tab -s 100 -k Return -s 2000
says "the reader trusts the vault" '"trusted"' "$FOCUS_CONFIG_DIR/focus.json"
look trusted
end
