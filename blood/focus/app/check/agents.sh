#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
ask() {
    python3 -I - "$run/focus" "$1" <<'P'
import glob, socket, sys
s = socket.socket(socket.AF_UNIX); s.settimeout(5); s.connect([path for path in glob.glob(sys.argv[1] + "/*.sock") if "launch-" not in path][0])
s.sendall(sys.argv[2].encode() + b"\n"); print(s.makefile().readline().strip())
P
}
answers() { local said; said=$(ask "$2" 2>&1 || true); if grep -q -- "$3" <<< "$said"; then echo "ok: $1"; else echo "FAILED: $1: $said"; failed=1; fi; }
start "$vault"
answers "a note opens at its line" '{"request":"open_note","path":"Projets/Alpha.md","line":5}' done
sleep 0.8
answers "the window says which note shows" '{"request":"current_note"}' Projets/Alpha.md
look agent
type_in -M ctrl -k End -m ctrl -s 200
answers "a text goes where the caret is" '{"request":"insert_at_cursor","text":" Trois."}' done
sleep 1.6
is "what the agent wrote is saved" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Trois.\n'
answers "a request that is none is refused" '{"request":"format_disk"}' failed
answers "a search shows" '{"request":"show_search","query":"Deux"}' done
sleep 0.6
look agent-search
end
