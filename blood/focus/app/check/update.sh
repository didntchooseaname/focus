#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
here=$(dirname "$0") releases=${FOCUS_RELEASES:?run tools/try-update.sh} port=${FOCUS_RELEASES_PORT:?}
unset FOCUS_ASSETS
first=$(dirname "$(dirname "$(readlink -f "$focus")")") tree=$run/apps/focus
focus=$tree/bin/focus
PYTHONUNBUFFERED=1 python3 -I "$here/releases.py" serve "$releases" "$port" > "$run/served" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; cleanup' EXIT
exec 3> >("$pointer")
click() { printf 'move %s %s\nclick left\n' $(($1 * 800 / 1280)) $(($2 * 600 / 820)) >&3; sleep 0.6; }
installed() { cat "$tree/share/focus/version"; }
is_later() { [ "$(installed)" = "$later" ]; }
alone() { [ ! -e "$run/apps/.focus-update" ]; }
put() { rm -rf "$run/apps"; mkdir -p "$run/apps"; cp -r "$first" "$tree"; }
take() {
    ask 'check for an update' 2500
    look "update-$1"
    click "$OFFER_X" "$OFFER_Y"
    for _ in 1 2 3; do soon is_later && break; done
    if is_later; then echo "ok: the later version is in place"; else echo "FAILED: $(installed) is installed"; tail -5 "$run/served"; failed=1; fi
    look "update-$1-ready"
}
OFFER_X=1184 OFFER_Y=63
put
before=$(installed) later=$(ls "$releases/download" | sed 's/^v//' | sort -V | tail -1)
start "$vault"
open_note alpha
at_end ' Un.'
take offered
holds "the one that runs waits beside it" test "$(readlink "/proc/$app/exe")" = "$run/apps/.focus-update/tree/bin/focus"
click "$OFFER_X" "$OFFER_Y"
restarted() { is_later && [ "$(readlink "/proc/$app/exe")" = "$focus" ] && alone; }
if soon restarted; then echo "ok: the later version runs, and nothing is left beside it"; else echo "FAILED: $(readlink "/proc/$app/exe") runs"; ls -A "$run/apps"; failed=1; fi
sleep 1.5
look update-restarted
at_end ' Deux.'
has "the note that showed is there again" 'Un\. Deux\.' "$vault/Projets/Alpha.md"
printf '# Venue\n\nV.' > "$vault/Venue.md"
sleep 1.5
grim "$run/before-venue.png"
if timeout 10 "$focus" "$vault/Venue.md"; then echo "ok: another launch hands over"; else echo "FAILED: another launch does not hand over"; failed=1; fi
turns "and the window turns to what it was given" venue before-venue
at_end ' Trois.'
has "where the reader writes at once" 'V\. Trois\.' "$vault/Venue.md"
is "and nowhere else" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Un. Deux.\n'
close
put
start "$vault"
take again
close
holds "the version before waits" test -e "$run/apps/.focus-update/tree/bin/focus"
env -u DISPLAY WAYLAND_DISPLAY=none timeout 20 "$focus" "$vault" >> "$run/out" 2>&1 || true
start "$vault"
if [ "$(installed)" = "$before" ]; then echo "ok: a version that finds no window gives its place back"; else echo "FAILED: $(installed) is installed"; failed=1; fi
soon alone || true
holds "and nothing is left beside it" alone
look update-back
exec 3>&-
end
