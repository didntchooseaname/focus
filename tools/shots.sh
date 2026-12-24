#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
program=$(realpath "${1:?usage: tools/shots.sh PROGRAM POINTER [DIR]}") hand=$(realpath "${2:?the pointer is missing}")
out=$(realpath -m "${3:-$root/media}")
mkdir -p "$out"
size=1600x1000
set -- "$program" "$hand" "$out"
source "$root/blood/focus/app/check/window.sh"
demo=$run/demo

settings() {
    rm -rf "$demo" "$FOCUS_CONFIG_DIR" "$FOCUS_DATA_DIR" "$FOCUS_CACHE_DIR"
    cp -r "$root/fixtures/demo-vault" "$demo"
    touch "$demo/Engagements/Northwind internal/README.md"
    mkdir -p "$FOCUS_CONFIG_DIR"
    printf '{"general": {"language": "%s", "welcome_shown": true}, "appearance": {"theme": "%s"}%s}' "${2:-en}" "$1" "${3:-}" > "$FOCUS_CONFIG_DIR/focus.json"
}
picture() { settings "$2" "${3:-en}" "${4:-}"; start "$demo"; "$1"; close; }
shoot() { sleep 0.6; grim "$out/$1.png"; echo "$out/$1.png"; }

hero() { open_note 'evidence handling'; ask 'Switch to Read'; shoot "hero-$tone"; }
live() { open_note 'evidence handling'; type_in -M ctrl -k Home -m ctrl -s 100 -k Down -k Down -k Down -k Down -k Down -k Down -s 200; shoot live-block; }
searching() { open_note 'severity and cvss'; type_in -M ctrl -M shift -k f -m shift -m ctrl -s 400 -s 20 'tag:cvss severity' -s 900; shoot search; }
graph() { ask 'Open the graph' 4000; shoot graph; }
diagrams() { open_note 'diagrams'; ask 'Switch to Read'; type_in -k Next -s 400 -k Next -s 400; shoot diagrams; }
palette() { open_note 'engagement lifecycle'; type_in -M ctrl -k k -m ctrl -s 300 -s 20 incident -s 500; shoot palette; }
preferences() { type_in -M ctrl -s 50 -k comma -m ctrl -s 900; shoot settings; }
arabic() { open_note 'home'; shoot arabic; }
ops() { open_note 'finding template'; type_in -M ctrl -M shift -k j -m shift -m ctrl -s 900; ask 'Show the journal'; shoot ops; }
hosts() { ask 'Show the hosts' 1200; shoot ops-hosts; }
findings() { ask 'Show the findings' 1200; type_in -k Down -s 300; shoot ops-findings; }

pentest=', "ops": {"enabled": true}'
for tone in dark light; do picture hero "$tone"; done
for one in live searching graph diagrams palette preferences; do picture "$one" dark; done
for one in ops hosts findings; do picture "$one" dark en "$pentest"; done
picture arabic dark ar
exit $failed
