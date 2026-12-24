#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
mkdir -p "$FOCUS_CONFIG_DIR"
wants() { printf '{"appearance":{"reading_font":"%s","code_font":"%s"}}' "$1" "$2" > "$FOCUS_CONFIG_DIR/focus.json"; }
printf '# Polices\n\nDes mots et du `code` ici.\n\n```\nlet x = 1\n```\n' > "$vault/Polices.md"
wants inter jetbrains
start "$vault"
open_note polices
grim "$run/fonts.png"; look fonts
close
wants sora jetbrains
start "$vault"
open_note polices
turns "the font of the words is the one that was chosen" fonts-words fonts
close
wants sora system
start "$vault"
open_note polices
turns "and so is that of the code" fonts-code fonts-words
end
