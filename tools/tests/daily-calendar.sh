#!/usr/bin/env bash
set -uo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
work="$root/target/test-daily-calendar"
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

month=$(date +%Y-%m)
day() { date -d "$month-01 +$(($1 - 1)) days" +%Y-%m-%d; }
printf '# %s\n\n- [ ] Call the client\n- [x] Send the report\n' "$(day 2)" > "$work/vault/Daily/$(day 2).md"
printf '# %s\n\nQuiet day.\n' "$(day 5)" > "$work/vault/Daily/$(day 5).md"
printf '# %s\n\n- [x] Rotate the keys\n' "$(day 9)" > "$work/vault/Daily/$(day 9).md"
printf '# %s\n\n- [ ] Review the findings\n- [ ] Book the room\n' "$(day 12)" > "$work/vault/Daily/$(day 12).md"
printf '# {{title}}\n\n## Plan\n\n## Log\n' > "$work/vault/Templates/Daily.md"
cp "$work/vault/Daily/$(day 5).md" "$work/day-5.md"

run calendar <<SCRIPT
set general.daily_folder Daily
set general.daily_template Templates/Daily.md
wait 800
palette >Show the calendar
wait 300
key enter
wait 800
shot calendar-today
key pageup
wait 500
shot calendar-previous-month
key pagedown
set general.week_start 1
wait 500
shot calendar-monday
set general.week_start 0
lang fr
wait 600
shot calendar-fr
lang ar
wait 600
shot calendar-ar
calendar $(day 5)
key right
wait 300
shot calendar-ar-right-key
lang zh-CN
wait 600
shot calendar-zh
lang en
wait 600
calendar $(day 5)
key enter
wait 800
tabs
focus calendar
calendar $(day 5)
key right
key down
wait 200
shot calendar-cursor
key enter
wait 1000
shot calendar-created
tabs
quit
SCRIPT
check "the script ran without an error" '! grep -q "script, line" "$work/calendar.log"'
check "Enter on a day with a note opens it untouched" 'cmp -s "$work/vault/Daily/$(day 5).md" "$work/day-5.md" && grep -q "tabs: .*$(day 5)" "$work/calendar.log"'
check "Enter on a day without a note creates it from the template" '[ "$(cat "$work/vault/Daily/$(day 13).md")" = "$(printf "# %s\n\n## Plan\n\n## Log" "$(day 13)")" ]'
check "the created note is opened" 'grep "tabs:" "$work/calendar.log" | tail -1 | grep -q "$(day 13)"'
check "no other daily note was created" '[ "$(ls "$work/vault/Daily" | grep -c "^$month")" = 5 ]'
exit $status
