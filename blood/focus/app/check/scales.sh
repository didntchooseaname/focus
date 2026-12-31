#!/usr/bin/env bash
size="1920x1230 scale 1.5"
source "$(dirname "$0")/window.sh"
start "$vault"
open_note alpha
grim "$run/scaled.png"; look scales
sharp() {
    python3 - "$run/scaled.png" <<'P'
import sys
from PIL import Image
picture = Image.open(sys.argv[1]).convert("L")
column = [picture.getpixel((480, y)) for y in range(100, 126)]
line = column.index(max(column))
sys.exit(not (picture.size == (1920, 1230) and column[line] > 200 and max(column[:line] + column[line + 1:]) < 40))
P
}
holds "at 150 % a thin line is on whole pixels" sharp
printf 'move 212 141\nwait 200\nclick left\nwait 300\n' | "$pointer" > /dev/null 2>&1
type_in -k End -s 100 -s 20 ' Fin.' -s 200
becomes "and a press goes where it is seen" Projets/Alpha.md '# Alpha\n\nUn. Fin.\n\n## Plan\n\nDeux.\n'
end
