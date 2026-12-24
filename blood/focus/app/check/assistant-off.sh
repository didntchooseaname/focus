#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
python3 -I "$(dirname "$0")/provider.py" "$run/port" "$run/asked" &
provider=$!
trap 'kill $provider 2>/dev/null || true; cleanup' EXIT
for _ in $(seq 100); do [ -s "$run/port" ] && break; sleep 0.05; done
mkdir -p "$FOCUS_CONFIG_DIR"
settings() {
    printf '{"ai": {"enabled": %s, "agent_socket": %s, "provider": "vllm", "provider_reviewed": true, "endpoints": [{"provider": "vllm", "base_url": "http://127.0.0.1:%s/v1", "model": "m"}]}}' \
        "$1" "$2" "$(cat "$run/port")" > "$FOCUS_CONFIG_DIR/focus.json"
}
question() { type_in -M ctrl -M shift -k a -m shift -m ctrl -s 500 -s 20 'Où est le plan ?' -s 200 -k Return -s 2500; }
agents() { find "$XDG_RUNTIME_DIR/focus" -name '*.sock' ! -name 'launch-*' 2>/dev/null; }
settings false false
start "$vault"
open_note accueil
look assistant-off
question
if [ ! -s "$run/asked" ]; then echo "ok: an assistant that is off asks nothing"; else echo "FAILED: it asked: $(head -c 200 "$run/asked")"; failed=1; fi
if [ -z "$(agents)" ]; then echo "ok: there is no socket for the agents"; else echo "FAILED: $(agents)"; failed=1; fi
close
cp "$run/vault/Accueil.md" "$run/before"
settings true true
start "$vault"
open_note accueil
question
has "an assistant that is on asks" 'plan' "$run/asked"
if [ -n "$(agents)" ]; then echo "ok: the agents have a socket"; else echo "FAILED: no socket for the agents"; failed=1; fi
end
