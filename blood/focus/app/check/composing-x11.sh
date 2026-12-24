#!/usr/bin/env bash
xwayland=force source "$(dirname "$0")/window.sh"
orders=$run/orders said=$run/said
mkfifo "$orders"; : > "$said"
mkdir -p "$vault/Notes" "$FOCUS_CONFIG_DIR"
echo '{"ai": {"enabled": true}}' > "$FOCUS_CONFIG_DIR/focus.json"
printf '# Titre\n\nmot\n' > "$vault/Notes/Lecture.md"
order() { echo "$*" > "$orders"; sleep 0.4; }
press_at() { printf 'move %d %d\nwait 200\nclick left\nwait 600\n' $(($1 * 800 / 1280)) $(($2 * 600 / 820)) | "$pointer"; }
shot() { grim -t ppm "$run/$1.ppm"; [ -z "$pictures" ] || cp "$run/$1.ppm" "$pictures/composing-x11-$1.ppm"; }
same() { shot now; cmp -s "$run/$1.ppm" "$run/now.ppm"; }
other() { ! same "$1"; }
alike() { soon same "$2" || true; holds "$1" same "$2"; }
unlike() { soon other "$2" || true; holds "$1" other "$2"; }
place() { grep '^caret' "$said" | tail -1; }
told() { [ "$(grep '^kind' "$said" | tail -1)" = "$1" ]; }

over_x11
start "$vault"
with fr
press '{ctrl+k}'
press 'Lecture{Return}'
press '{ctrl+End}'
press 'a'
becomes "without an input method the keys write" Notes/Lecture.md '# Titre\n\nmota\n'

python3 -B "$(dirname "$0")/ibus.py" "$orders" "$said" "$run/method" & method=$!
trap 'kill "$method" 2> /dev/null || true; cleanup' EXIT
has "the input method listens" "^ready" "$said"
mkdir -p "$HOME/.config/ibus/bus"
number=$(cat "$run/display"); number=${number#*:}
echo "IBUS_ADDRESS=unix:path=$run/method" > "$HOME/.config/ibus/bus/$(cat /etc/machine-id)-unix-${number%%.*}"
sleep 5.5
press 'b'
has "one that comes later is found" "^FocusIn" "$said"
says "it hears that the note is written in" "^kind 0 0" "$said"
press 'c'
becomes "a key that it does not take writes" Notes/Lecture.md '# Titre\n\nmotabc\n'

sleep 2.5; shot before
here=$(place)
order compose にほん
shot composed
unlike "what is composed shows in the note" before
there=$(place)
holds "the candidates go along with it" test "$there" != "$here" -a -n "$here"
within() { read -r _ x y _ <<< "$there"; [ "$x" -ge "$1" ] && [ "$x" -le "$2" ] && [ "$y" -ge "$3" ] && [ "$y" -le "$4" ]; }
holds "and are at the caret, on the line that is written" within 410 435 165 195
order choose 日本
becomes "what is chosen is written where the caret was" Notes/Lecture.md '# Titre\n\nmotabc日本\n'
order compose 하
order follow 한/그
order choose 글
becomes "a syllable is written while the next one is composed" Notes/Lecture.md '# Titre\n\nmotabc日本한글\n'
press '{ctrl+z}'
becomes "what is chosen one after the other is undone as one word" Notes/Lecture.md '# Titre\n\nmotabc日本\n'
sleep 2.5; shot before
order compose ab
unlike "it shows again" before
order leave
alike "what the method gives up goes" before

order compose de
order silent
press 'fgh'
becomes "a method that stops answering holds nothing back, and what it had composed stays" Notes/Lecture.md '# Titre\n\nmotabc日本defgh\n'
order speak
has "it is told to give up what it made of the late key" "^Reset" "$said"
order compose に
order choose 二
press 'i'
becomes "and it composes again once it answers" Notes/Lecture.md '# Titre\n\nmotabc日本defgh二i\n'

here=$(place)
press '{ctrl+k}'
sleep 0.5
there=$(place)
holds "in a field the candidates are at the caret of the field" test "$there" != "$here"
order compose Alp
order choose alpha
press '{Return}'
press '{ctrl+End}'
press 'x'
becomes "what is chosen in a field is searched" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux.x\n'

press '{ctrl+shift+a}'
press_at 1020 264
press_at 1040 294
has "it hears that a secret is written" "^kind 8 2048" "$said"
shot before
order compose abc
shot secret
unlike "what is composed in the field of a secret has marks" before
order compose xyz
alike "and is not shown" secret
order clear
press_at 640 500
soon told "kind 0 0" || true
holds "and that it is over" told "kind 0 0"
press '{ctrl+End}'
order compose jk
kill "$method"; wait "$method" 2> /dev/null || true
press 'l'
becomes "when it ends, what it had composed stays and the keys go on" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux.xjkl\n'
press '{F12}'
stop
cat "$run/out"
exit $failed
