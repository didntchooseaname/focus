#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
start "$vault"
type_in -M ctrl -M shift -k p -m shift -m ctrl -s 400 -s 20 help -s 400
look manual-palette
type_in -k Return -s 1200
look manual
type_in -s 20 'xyz' -s 300
look manual-typed
"$pointer" <<'P' > /dev/null
move 237 230
wait 200
click left
wait 900
P
look manual-link
type_in -M alt -k Left -m alt -s 700
look manual-back
holds "the help writes nothing in the vault" test -z "$(find "$vault" -newer "$run" -name '*.md' -path '*help*')"
end
