#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
other=$run/autre; mkdir -p "$other" "$FOCUS_CONFIG_DIR"
printf '# Ailleurs\n\nLoin.\n' > "$other/Ailleurs.md"
printf '{"vaults": {"recent": ["%s", "%s"]}}' "$vault" "$other" > "$FOCUS_CONFIG_DIR/focus.json"
start "$vault"
type_in -M ctrl -M shift -k o -m shift -m ctrl -s 400
look vaults
type_in -s 20 autre -s 300 -k Return -s 1500
type_in -M ctrl -k k -m ctrl -s 300 -s 20 ailleurs -s 300 -k Return -s 600 -M ctrl -k End -m ctrl -s 20 ' Ici.' -s 1500
says "the palette goes to another vault" '^Loin. Ici.$' "$other/Ailleurs.md"
look vaults-other
end
