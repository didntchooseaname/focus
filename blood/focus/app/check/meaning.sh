#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
serve() {
    rm -f "$run/port"
    python3 -I "$(dirname "$0")/provider.py" "$run/port" "$run/asked" "$@" &
    provider=$!
    for _ in $(seq 100); do [ -s "$run/port" ] && break; sleep 0.05; done
}
serve
trap 'kill $provider 2>/dev/null || true; cleanup' EXIT
port=$(cat "$run/port")
mkdir -p "$FOCUS_CONFIG_DIR"
printf '{"search": {"semantic": true, "semantic_url": "http://127.0.0.1:%s/v1", "semantic_model": "m"}}' "$port" > "$FOCUS_CONFIG_DIR/focus.json"
printf '# Maison\n\nLe chat miaule la nuit.\n' > "$vault/Maison.md"
printf '# Garage\n\nUn moteur de voiture à réparer.\n' > "$vault/Garage.md"
printf '# Cuisine\n\nDu pain, de la farine et un four.\n' > "$vault/Cuisine.md"
start "$vault"
sleep 1
look meaning-start
says "the notes are read by the model" 'chat miaule' "$run/asked"
type_in -M ctrl -M shift -k f -m shift -m ctrl -s 300 -s 20 'félin' -s 1500
look meaning-found
type_in -k Down -s 200
look meaning-chosen
type_in -k Return -s 500 -M ctrl -k End -m ctrl -s 100 -s 20 'Vu.' -s 1200
becomes "a note is found by what it means" Maison.md '# Maison\n\nLe chat miaule la nuit.Vu.\n'
kill $provider; wait $provider 2>/dev/null || true
type_in -M ctrl -M shift -k f -m shift -m ctrl -s 300 -M ctrl -k a -m ctrl -s 20 'conduire' -s 2500
look meaning-lost
serve "$port"
"$pointer" <<P >/dev/null 2>&1
move 30 546
wait 200
click left
wait 1500
P
look meaning-back
type_in -M ctrl -M shift -k f -m shift -m ctrl -s 200 -k Down -s 100 -k Return -s 500 -M ctrl -k End -m ctrl -s 100 -s 20 'Lu.' -s 1200
becomes "and again once the server is back" Garage.md '# Garage\n\nUn moteur de voiture à réparer.Lu.\n'
type_in -k F12
stop
kill $provider; wait $provider 2>/dev/null || true
echo "== an online service, played on this machine"
export https_proxy=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9
sent=$run/sent mood=$run/mood
: > "$sent"; : > "$mood"
rm -f "$run/port"
python3 -I "$(dirname "$0")/provider.py" "$run/port" "$sent" 0 "$mood" &
provider=$!
soon test -s "$run/port"
port=$(cat "$run/port")
mkdir -p "$vault/Engagements/Acme"
printf -- '---\nvars:\n  PASSWORD: Hiver2031pluie\n---\n# Acme\n\nUn bateau.\n' > "$vault/Engagements/Acme/README.md"
printf '# Coffre\n\nUn chat garde Hiver2031pluie et du pain.\n' > "$vault/Coffre.md"
printf '{"search": {"semantic": true, "semantic_service": "other", "semantic_online_url": "http://127.0.0.1:%s/v1", "semantic_online_model": "m"}}' "$port" > "$FOCUS_CONFIG_DIR/focus.json"
kept() { cat "$FOCUS_CONFIG_DIR"/vaults/*.json 2>/dev/null; }
said() { kept | tr -d ' \n' | grep -q "\"said\":\"$1\""; }
count() { wc -l < "$sent"; }
search() { type_in -M ctrl -M shift -k f -m shift -m ctrl -s 300 -M ctrl -k a -m ctrl -s 20 "$1" -s "${2:-1800}"; }
press() { "$pointer" <<P >/dev/null 2>&1
move $1 $2
wait 200
click left
wait ${3:-600}
P
}
start "$vault"
search félin
look service-unasked
holds "nothing is sent before the reader is asked" test ! -s "$sent"
press 44 546
look service-question
type_in -k Return -s 1500
holds "Enter on the question sends nothing" test ! -s "$sent"
holds "the refusal is kept for this vault" said no
look service-refused
press 44 546 1500
look service-question-again
type_in -k Tab -s 200 -k Return -s 2500
holds "the reader says yes" said yes
has "the notes go to the service then" 'chat miaule' "$sent"
holds "no secret goes with them" test -z "$(grep Hiver2031pluie "$sent")"
holds "no engagement goes either" test -z "$(grep 'Un bateau' "$sent")"
search 'félin '
look service-found
has "what is searched goes too" '"félin"' "$sent"
echo busy > "$mood"
search conduire 2500
look service-busy
: > "$mood"
search 'conduire ' 3500
look service-back
setting() { type_in -M ctrl -k comma -m ctrl -s 500 -M ctrl -k f -m ctrl -s 200 -s 20 "$1" -s 500 -k Down -s 200; }
leave() { type_in -k Escape -s 200 -k Escape -s 300; }
setting semantic
look service-settings
leave
setting semantic_account
type_in -k Return -s 1500
look service-stopped
holds "a stop takes the yes back" said no
before=$(count)
leave
type_in -M ctrl -k End -m ctrl -s 100 -s 20 'Farine.' -s 3500
is "the note is written" Garage.md '# Garage\n\nUn moteur de voiture à réparer.Lu.Farine.\n'
holds "nothing more is sent after the stop" test "$(count)" = "$before"
index() { find "$FOCUS_CACHE_DIR" -name 'meaning-other.bin' | grep -q .; }
holds "the index is still there" index
setting semantic_account
type_in -k Tab -s 200 -k Return -s 300
look service-discarding
type_in -k Return -s 1200
if index; then echo "FAILED: the index is discarded"; failed=1; else echo "ok: the index is discarded"; fi
leave
setting semantic_service
type_in -k Return -s 500
look service-menu
type_in -k Up -s 100 -k Return -s 1500
look service-without-key
holds "another service is chosen" grep -q '"semantic_service": *"voyage"' "$FOCUS_CONFIG_DIR/focus.json"
type_in -k Return -s 500 -k Down -s 100 -k Return -s 1000
leave
setting semantic_online_model
type_in m2 -k Return -s 2000
leave
setting semantic_account
type_in -k Return -s 1000
look service-changed
type_in -k Return -s 1000
look service-changed-no
answered() { kept | tr -d ' \n' | grep -q "/v1m2\",\"said\":\"no\""; }
holds "the answer is about the new model" answered
holds "nothing was sent for them" test "$(count)" = "$before"
type_in -k F12
stop
faces() {
    printf '{"general": {"language": "%s"}, "appearance": {"theme": "%s"}, "search": {"semantic": true, "semantic_service": "other", "semantic_online_url": "http://127.0.0.1:%s/v1", "semantic_online_model": "%s"}}' "$1" "$2" "$port" "$2" > "$FOCUS_CONFIG_DIR/focus.json"
    start "$vault"
    search félin
    look "service-$1-$2-unasked"
    press "$3" 546
    look "service-$1-$2-question"
    type_in -k Tab -s 200 -k Return -s 2500
    look "service-$1-$2-sent"
    setting semantic
    look "service-$1-$2-settings"
}
faces en light 44
holds "a yes sends the notes again" test "$(count)" -gt "$before"
type_in -k F12
stop
faces ar dark 756
end
