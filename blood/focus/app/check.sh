#!/usr/bin/env bash
set -uo pipefail
here=$(dirname "$0")/check out=$(mktemp -d) failed=0 most=${FOCUS_CHECK_PARTS:-$((($(nproc) + 1) / 2))}
parts=(
    notes files writing handles settings syncing panels templates assistant trust engagement links pictures agents accents
    halves tabs slides launches graph images handing outline formulas source drawings copies vaults arrivals drops refused replace undo pinned window-keys merge rights assistant-off films
    tables blocks queries properties manual meaning at-rest menus crash no-screen theme notices exam choosing languages readers composing composing-x11 fonts reading embeds marking pdf emoji scales
)
trap 'rm -rf "$out"' EXIT
for part in "${parts[@]}"; do
    while [ "$(jobs -rp | wc -l)" -ge "$most" ]; do wait -n; done
    { bash "$here/$part.sh" "$@" > "$out/$part" 2>&1; echo $? > "$out/$part.code"; } &
done
wait
for part in "${parts[@]}"; do
    [ "$(cat "$out/$part.code")" = 0 ] || failed=1
    echo "== $part"; cat "$out/$part"
done
exit $failed
