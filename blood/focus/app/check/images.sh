#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
paint() { python3 -I - "$1" "$2" <<'P'
import struct, sys, zlib
color = bytes.fromhex(sys.argv[2])
rows = b"".join(b"\0" + color * 240 for _ in range(120))
part = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
open(sys.argv[1], "wb").write(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", 240, 120, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b""))
P
}
paint "$vault/rouge.png" c03030
printf '# Vue\n\nAvant.\n\n![[rouge.png]]\n\nEntre.\n\n![[bleu.png]]\n\nFin.\n' > "$vault/Vue.md"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 vue -s 300 -k Return -s 1500
grim "$run/images.png"; look images
paint "$vault/bleu.png" 3050c0
sleep 1
turns "a picture shows once its file comes" images-both images
type_in -M ctrl -k k -m ctrl -s 300 -s 20 alpha -s 300 -M ctrl -k Return -m ctrl -s 700
type_in -M ctrl -k Tab -m ctrl -s 1200
grim "$run/images-again.png"; look images-again
type_in -M ctrl -k Home -m ctrl -k Down -s 100 -k Down -s 300
look images-caret
type_in -M shift -k F10 -m shift -s 500
look images-menu
type_in -k Escape -s 200 -M ctrl -k End -m ctrl -s 100 ' F.' -s 1500
says "the note is written as before" '^Fin. F.$' "$vault/Vue.md"
cat > "$vault/plan.svg" <<'X'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 200" font-family="Helvetica, sans-serif">
<rect x="1" y="1" width="438" height="198" rx="8" fill="#eef2ff" stroke="#6366f1"/>
<text x="50%" y="34" font-size="22" font-weight="bold" text-anchor="middle" fill="#1e1b4b">Plan du r&#233;seau</text>
<g fill="#334155" font-size="14"><text x="20" y="70">Acc&#232;s <tspan fill="#dc2626" font-style="italic">ferm&#233;</tspan> et <tspan font-family="monospace">10.0.0.1</tspan></text>
<text x="420" y="70" text-anchor="end">H<tspan baseline-shift="sub" font-size="10">2</tspan>O, 25 &#176;C</text>
<text x="420" y="100" direction="rtl">السلام عليكم</text>
<text x="20" y="100" text-decoration="underline">souligne</text><text x="20 34 48 62" y="130 136 130 136">vagu</text>
<text x="220" y="130" dominant-baseline="middle" textLength="200">sur deux cents</text><path d="M210 130h220" stroke="#94a3b8" fill="none"/>
<text transform="translate(20 188) rotate(-12)" font-size="18" fill="none" stroke="#059669">contour</text></g></svg>
X
printf '# Plan\n\n![[plan.svg]]\n\nFin.\n' > "$vault/Plan.md"
type_in -M ctrl -k k -m ctrl -s 300 -s 20 plan -s 300 -k Return -s 1500
grim "$run/images-words.png"; look images-words
python3 -I - "$vault" <<'P'
import struct, sys
wide, high = 160, 80
pixels = b"".join(bytes((x * 255 // wide, y * 255 // high, 90)) for y in range(high) for x in range(wide))
packed = b"".join(bytes([len(part) - 1]) + part for part in (pixels[i:i + 128] for i in range(0, len(pixels), 128)))
tags = [(256, wide), (257, high), (258, 8), (259, 32773), (262, 2), (273, 8), (277, 3), (278, high), (279, len(packed))]
listed = struct.pack("<H", len(tags)) + b"".join(struct.pack("<HHII", tag, 4, 1, value) for tag, value in tags) + bytes(4)
tiff = b"II*\0" + struct.pack("<I", 8 + len(packed)) + packed + listed
image = struct.pack("<IiiHHIIiiII", 40, 48, 96, 1, 32, 0, 0, 0, 0, 0, 0) + bytes((200, 90, 30, 255)) * 48 * 48 + bytes(8 * 48)
icon = struct.pack("<HHHBBBBHHII", 0, 1, 1, 48, 48, 0, 0, 1, 32, len(image), 22) + image
for name, data in (("scan.tif", tiff), ("signe.ico", icon)):
    open(f"{sys.argv[1]}/{name}", "wb").write(data)
P
printf '# Archives\n\n![[scan.tif]]\n\n![[signe.ico]]\n\nFin.\n' > "$vault/Archives.md"
open_note archives
sleep 1
look images-old
end
