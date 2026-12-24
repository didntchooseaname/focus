#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$root/target/toolkit
side=$out/gpui-src
rev=$(git -C "$root" rev-parse --verify --quiet bench-gpui^{commit}) || { echo "the branch bench-gpui is missing" >&2; exit 2; }
mkdir -p "$out"
if [ "$(cat "$out/gpui.rev" 2>/dev/null)" != "$rev" ] || [ ! -x "$out/toolkit-gpui" ]; then
    rm -rf "$side" && mkdir -p "$side"
    git -C "$root" archive "$rev" -- . ':(exclude)blood' | tar -x -C "$side"
    (cd "$side" && CARGO_TARGET_DIR=$out/gpui-target nix develop "path:$side" -c \
        cargo build --release --locked -p toolkit-gpui -j "${BENCH_JOBS:-4}" \
        --config 'profile.release.lto="thin"' --config 'profile.release.codegen-units=16')
    cp "$out/gpui-target/release/toolkit-gpui" "$out/toolkit-gpui"
    echo "$rev" > "$out/gpui.rev"
fi
nix develop "$root" -c sh -c 'cd "$1/blood" && blood build bench.toolkit.main -o "$2/toolkit-blood" && "$BLOOD_CC" -O2 "$1/bench/toolkit/count.c" -o "$2/count"' sh "$root" "$out"
[ -n "${BENCH_BUILD_ONLY:-}" ] && exit 0
exec 9> "${XDG_RUNTIME_DIR:-/tmp}/focus-capture.lock"
flock -w 300 9
"$root/tools/capture-env.sh" ensure
TOOLKIT_FONTS=$root/assets/fonts nix develop "$root" -c python3 "$root/bench/toolkit/run.py" "$out/count" "$out/toolkit-gpui" "$out/toolkit-blood" "$@" 9>&-
