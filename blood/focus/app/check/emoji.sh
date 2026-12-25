#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
printf '# Fête 🎉\n\nMains 👍 👍🏽 ☝️, famille 👨‍👩‍👧‍👦, drapeaux 🇫🇷 🏴󠁧󠁢󠁥󠁮󠁧󠁿, touches 1️⃣, cœurs ❤️ et ❤.\n\nFin' > "$vault/Emoji.md"
start "$vault"
type_in -M ctrl -k k -m ctrl -s 200 -s 20 emoji -s 200 -k Return -s 600
look emoji
type_in -M ctrl -k a -m ctrl -s 200 -M ctrl -k c -m ctrl -s 400
wl-paste -n > "$run/copied"
if cmp -s "$run/copied" "$vault/Emoji.md"; then echo "ok: emoji are copied as they are"; else echo "FAILED: emoji are copied as they are"; failed=1; fi
type_in -M ctrl -k End -m ctrl -s 150 " 👨‍👩‍👧‍👦" -s 200 -k BackSpace -s 200 "x" -s 200
printf '🇫🇷👩🏽‍💻1️⃣🏴󠁧󠁢󠁥󠁮󠁧󠁿' | wl-copy
sleep 0.3
type_in -M ctrl -k v -m ctrl -s 400 -k Left -s 100 -k Left -s 100 "|" -s 100 -k Left -k BackSpace -s 100 -k Delete -s 1500
is "an emoji of several characters is written, passed and deleted as one" Emoji.md \
    '# Fête 🎉\n\nMains 👍 👍🏽 ☝️, famille 👨‍👩‍👧‍👦, drapeaux 🇫🇷 🏴󠁧󠁢󠁥󠁮󠁧󠁿, touches 1️⃣, cœurs ❤️ et ❤.\n\nFin x🇫🇷1️⃣🏴󠁧󠁢󠁥󠁮󠁧󠁿'
type_in -k F12
stop
exit $failed
