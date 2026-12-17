#!/usr/bin/env bash
set -uo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
work="$root/target/test-conflict-merge"
rm -rf "${work:?}" && mkdir -p "$work/config"
cp -r "$root/fixtures/demo-vault" "$work/vault"
echo '{"language": "en"}' > "$work/config/settings.json"
export FOCUS_CACHE_DIR=$work/cache FOCUS_DATA_DIR=$work/data
status=0
check() { if eval "$2"; then echo "ok   $1"; else echo "FAIL $1"; status=1; fi; }
run() {
    local name=$1
    cat > "$work/$name.focus"
    FOCUS_CONFIG_DIR=$work/config FOCUS_SHOT_DIR=$work "$root/tools/shot.sh" "$work/$name.focus" "$work/vault" >"$work/$name.log" 2>&1
}
versions_of() {
    local file
    for file in "$work"/data/history/*/notes/*/path; do
        [ "$(cat "$file")" = "$1" ] && ls "$(dirname "$file")" | grep -v '^path$'
    done
    return 0
}
stored() { find "$work"/data/history/*/blobs -type f -exec cmp -s "$1" {} \; -print | grep -q .; }

copy="Plan.sync-conflict-20261216-101500-MFZWI3D.md"
lines() { for i in $(seq "$1" "$2"); do echo "Line $i of the plan."; done; }
mkdir -p "$work/vault/Sync"
{ echo "# Plan"; echo; lines 1 12; echo "Laptop: booked the room."; } > "$work/vault/Sync/Plan.md"
{ echo "# Plan, from the phone"; echo; lines 1 5; lines 7 12; echo "Phone: called the client."; } > "$work/vault/Sync/$copy"
touch -d "2026-12-16 10:15" "$work/vault/Sync/$copy"
cp "$work/vault/Sync/Plan.md" "$work/plan-before.md"
{ echo "# Plan, from the phone"; echo; lines 1 12; echo "Laptop: booked the room."; echo "Phone: called the client."; } > "$work/plan-merged.md"

run merge <<SCRIPT
wait 800
open Sync/Plan.md
palette >Show the versions of the note
wait 300
key enter
wait 1500
shot merge-list
merge open
wait 600
shot merge-open
merge take 1 copy
key down
key down
key b
wait 300
shot merge-chosen
lang ar
wait 600
shot merge-ar
lang en
wait 600
merge save
wait 1500
shot merge-saved
merge trash
wait 1500
shot merge-trashed
key escape
wait 800
tabs
quit
SCRIPT
check "the script ran without an error" '! grep -q "script, line" "$work/merge.log"'
check "the note holds the chosen blocks" 'cmp -s "$work/vault/Sync/Plan.md" "$work/plan-merged.md"'
check "the text the merge replaced is kept as a version" 'stored "$work/plan-before.md" && versions_of Sync/Plan.md | grep -q -- "-r-"'
check "the copy went to the trash" '[ ! -e "$work/vault/Sync/$copy" ] && find "$work/vault/.trash" -name "$copy" | grep -q .'

{ echo "# Plan"; echo; echo "Rewritten by another program."; } > "$work/plan-elsewhere.md"
cp "$work/plan-merged.md" "$work/vault/Sync/Plan.md"
{ echo "# Plan, from the tablet"; echo; lines 1 12; } > "$work/vault/Sync/$copy"
run refused <<SCRIPT
wait 800
open Sync/Plan.md
palette >Show the versions of the note
wait 300
key enter
wait 1500
merge open
wait 400
merge all copy
disk Sync/Plan.md $work/plan-elsewhere.md
wait 1500
merge save
wait 1500
shot merge-refused
quit
SCRIPT
check "the second script ran without an error" '! grep -q "script, line" "$work/refused.log"'
check "a note changed on disk is not overwritten by the merge" 'cmp -s "$work/vault/Sync/Plan.md" "$work/plan-elsewhere.md"'
check "the copy is still there after the refusal" '[ -e "$work/vault/Sync/$copy" ]'
exit $status
