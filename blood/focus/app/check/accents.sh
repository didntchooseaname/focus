#!/usr/bin/env bash
xwayland=force source "$(dirname "$0")/window.sh"
mkdir -p "$vault/Notes"
printf '# Essai\n\n' > "$vault/Notes/Essai.md"
printf '# Fête\n\nIci.\n' > "$vault/Notes/Fête.md"
press_at() { printf 'move %d %d\nwait 200\nclick left\nwait 600\n' $(($1 * 800 / 1280)) $(($2 * 600 / 820)) | "$pointer"; }
shot() { grim -t ppm "$run/$1.ppm"; [ -z "$pictures" ] || cp "$run/$1.ppm" "$pictures/accents-$1.ppm"; }
rested() { sleep 2.5; shot "$1"; }
same() { shot now; cmp -s "$run/$1.ppm" "$run/now.ppm"; }
other() { ! same "$1"; }
alike() { soon same "$2" || true; holds "$1" same "$2"; }
unlike() { soon other "$2" || true; holds "$1" other "$2"; }
written='# Essai\n\n'
writes() {
    with "$1"
    press '^e¨i^E{Compose}oe^x^¨i{Compose}oq '
    written+='êïÊœ^x^ïoq '
    becomes "$2: an accent and its letter, the Compose key, and what goes with nothing" Notes/Essai.md "$written"
}

start "$vault"
open_note Essai
type_in -M ctrl -k End -m ctrl -s 300
writes 'us(intl)' "a US keyboard with accents"
writes 'fr(bepo)' "a bépo keyboard"
writes fr "a French keyboard"
rested before
press '^'
unlike "an accent that waits shows" before
shot waiting
press '{Escape}'
alike "Escape gives it up" before
press '{Compose}'
unlike "the Compose key shows that it waits" before
press '{BackSpace}'
alike "Backspace gives it up, and takes nothing else" before
press 'f^ete'
written+='fête'
becomes "a word is written with its accent" Notes/Essai.md "$written"
type_in -M ctrl -k z -m ctrl -s 300
written=${written%fête}
becomes "and undone as one word" Notes/Essai.md "$written"
press '^{Return}a'
written+='^\na'
becomes "a key that writes nothing does what it does after the accent" Notes/Essai.md "$written"
press '^'
press_at 640 142
press 'b'
becomes "a click has the accent written where it waited" Notes/Essai.md "${written/Essai/Essaib}^"

type_in -M ctrl -k k -m ctrl -s 300
shot field
press '^'
unlike "it shows in a field too" field
press '{Escape}'
alike "where Escape gives it up, and closes nothing" field
press 'f^ete'
type_in -M ctrl -k z -m ctrl -s 300
alike "a word with its accent is undone at once there" field
press 'f^ete'
type_in -k Return -s 600
at_end x
becomes "what is written in the field is found" Notes/Fête.md '# Fête\n\nIci.x\n'
close

printf '# Essai\n\n' > "$vault/Notes/Essai.md"
written='# Essai\n\n'
over_x11
start "$vault"
with fr
press '{ctrl+k}'
press 'Essai{Return}'
press '{ctrl+End}'
writes 'us(intl)' "X11, a US keyboard with accents"
writes 'fr(bepo)' "X11, a bépo keyboard"
writes fr "X11, a French keyboard"
rested before
press '^'
unlike "X11: an accent that waits shows" before
press '{Escape}'
alike "X11: Escape gives it up" before
press '{F12}'
stop
cat "$run/out"
exit $failed
