#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
orders=$run/orders said=$run/said
mkfifo "$orders"
compose() { python3 -B "$(dirname "$0")/composer.py" "$@"; }
mkdir -p "$vault/Notes" "$FOCUS_CONFIG_DIR"
echo '{"ai": {"enabled": true}}' > "$FOCUS_CONFIG_DIR/focus.json"
printf '# Titre\n\nun mot\n' > "$vault/Notes/Lecture.md"
printf '# عنوان\n\nمرحبا\n' > "$vault/Notes/عربي.md"
start "$vault"
compose "$orders" "$said" & method=$!
wtype -s 100000 & keyboard=$!
trap 'kill "$method" "$keyboard" 2> /dev/null || true; cleanup' EXIT
has "the compositor has the input method" "^ready" "$said"
order() { echo "$*" > "$orders"; sleep 0.4; }
press_at() { printf 'move %d %d\nwait 200\nclick left\nwait 600\n' $(($1 * 800 / 1280)) $(($2 * 600 / 820)) | "$pointer"; }
place() { grim -t ppm - | compose where; }
shot() { grim -t ppm "$run/$1.ppm"; [ -z "$pictures" ] || cp "$run/$1.ppm" "$pictures/composing-$1.ppm"; }
same() { shot now; cmp -s "$run/$1.ppm" "$run/now.ppm"; }
other() { ! same "$1"; }
alike() { soon same "$2" || true; holds "$1" same "$2"; }
unlike() { soon other "$2" || true; holds "$1" other "$2"; }

open_note Lecture
type_in -k Down -k End -k Left -k Left -s 300
says "it hears that the note is written in" "^kind 0 0" "$said"
: > "$said"
shot before
order compose にほん
unlike "what is composed shows in the note" before
order choose 日本
becomes "what is chosen is written where the caret was" Notes/Lecture.md '# Titre\n\nun m日本ot\n'
order compose 하
order follow 한/그
order choose 글
becomes "a syllable is written while the next one is composed" Notes/Lecture.md '# Titre\n\nun m日本한글ot\n'
type_in -M ctrl -k z -m ctrl -s 300
becomes "what is chosen one after the other is undone as one word" Notes/Lecture.md '# Titre\n\nun m日本ot\n'
sleep 2.5
shot before
order compose ab
order leave
alike "what the method gives up without a word goes too" before
if grep -q "^on" "$said"; then echo "FAILED: it was called again while the caret moved"; failed=1; else echo "ok: a caret that moves does not call it again"; fi

type_in -k Left -s 300; shot before; type_in -k Right -s 300
order compose ab
type_in -k Left -s 400
alike "a key gives up what is composed" before
type_in -k Right -s 300
order compose ab; shot composed
order choose ab
unlike "what is composed has a line under it" composed
type_in -M ctrl -k z -m ctrl -s 300

open_note عربي
type_in -M ctrl -k End -m ctrl -s 300
order compose كل; here=$(place)
order compose كلمةكلمة; there=$(place)
holds "in a note read from the right, what is composed goes on to the left" test -n "$there" -a "${there%% *}" -lt "${here%% *}"
order clear
open_note Lecture

type_in -M ctrl -k k -m ctrl -s 300
here=$(place)
order compose Alp
holds "in a field, the candidates go on with what is composed" test "$(place)" != "$here" -a -n "$here"
order choose مرحبا
here=$(place)
order compose كلمة
holds "and stay at the left in one that is read from the right" test "$(place)" = "$here" -a -n "$here"
order clear
type_in -M ctrl -k a -m ctrl -s 100
order choose alpha
type_in -k Return -s 600
at_end ' x'
becomes "what is chosen in a field is searched" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. x\n'

type_in -M ctrl -M shift -k a -m shift -m ctrl -s 300
press_at 1020 264
press_at 1040 294
has "it hears that a secret is written" "^kind 192 8" "$said"
shot before
order compose abc
shot secret
unlike "what is composed in the field of a secret has marks" before
order compose xyz
alike "and is not shown" secret
order choose xyz
: > "$said"
open_note Lecture
has "and that it is over" "^kind 0 0" "$said"
close
kill "$method" "$keyboard" 2> /dev/null || true
cat "$run/out"
exit $failed
