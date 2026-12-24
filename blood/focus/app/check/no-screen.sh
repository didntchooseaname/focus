#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
over() {
    for _ in $(seq $(($1 * 10))); do
        kill -0 "$app" 2> /dev/null || { code=0; wait "$app" 2> /dev/null || code=$?; return 0; }
        sleep 0.1
    done
    return 1
}
spent() { awk '{print $14 + $15}' "/proc/$app/stat"; }

env -u DISPLAY WAYLAND_DISPLAY=none "$focus" "$vault" >> "$run/out" 2>&1 &
app=$!
if over 15; then holds "without a screen, Focus ends with 1" test "$code" = 1; else echo "FAILED: without a screen, Focus goes on after 15 seconds"; failed=1; kill "$app"; wait "$app" || true; fi
says "and says why" 'no screen' "$run/out"
start "$vault"
holds "the next start has its window" kill -0 "$app"

open_note alpha
type_in -M ctrl -k End -m ctrl -s 100 " Trois."
holds "it waits before it saves" bash -c "! grep -q Trois '$vault/Projets/Alpha.md'"
kill -KILL "$sway"
{ wait "$sway"; } 2> /dev/null || true
before=$(spent)
if over 15; then echo "ok: Focus ends with the screen (code $code)"; else
    echo "FAILED: Focus goes on 15 seconds after its screen went, with $(($(spent) - before)) hundredths of a second of processor"; failed=1
    kill "$app"; wait "$app" || true
fi
is "what was written is in the note" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Trois.\n'
sway=
exit $failed
