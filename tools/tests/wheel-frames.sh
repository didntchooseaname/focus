#!/usr/bin/env bash
set -uo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
work=$root/target/wheel-frames
rm -rf "$work" && mkdir -p "$work" && cp -r "$root/fixtures/vault" "$work/vault"
cat >"$work/scroll.focus" <<'EOF'
open Rendu/Tout le Markdown.md
view live
wait 800
stamp wheel
wheel 5 50
wait 600
stamp swipe
swipe 240 96
wait 1800
stamp end
quit
EOF
WAYLAND_DEBUG=1 "$root/tools/shot.sh" "$work/scroll.focus" "$work/vault" >"$work/scroll.log" 2>&1
python3 - "$work/scroll.log" <<'PY'
import re, sys
def ms(t):
    h, m, s = t.split(":")
    return (int(h) * 3600 + int(m) * 60 + float(s)) * 1000
phases, phase = {"wheel": [], "swipe": []}, None
for line in open(sys.argv[1], errors="replace"):
    m = re.match(r"\[(\d\d:\d\d:\d\d\.\d+)\] (.*)", line)
    if not m:
        continue
    t, rest = ms(m.group(1)), m.group(2)
    if rest.startswith("stamp "):
        phase = rest[6:]
    elif phase in phases and re.search(r"-> wl_surface[@#]\d+\.commit\(", rest):
        phases[phase].append(t)
if phase != "end":
    sys.exit("FAIL no stamps in the log")
failed = False
for name, least in [("wheel", 250), ("swipe", 600)]:
    seen = phases[name]
    if len(seen) < 2:
        print(f"FAIL {name}: {len(seen)} frames")
        failed = True
        continue
    gaps = [b - a for a, b in zip(seen, seen[1:])]
    span = seen[-1] - seen[0]
    late = sum(1 for g in gaps if g > 34)
    print(f"{name}: {len(seen)} frames over {span:.0f} ms, longest gap {max(gaps):.1f} ms, {late} gaps over two frames")
    if span < least or late > 1:
        print(f"FAIL {name}: the motion lasted {span:.0f} ms (at least {least}) with {late} late frames")
        failed = True
sys.exit(1 if failed else 0)
PY
