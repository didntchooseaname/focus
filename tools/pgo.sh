#!/usr/bin/env bash
# Builds target/release/focus laid out for its use: a first build counts the code that runs while
# tools/pgo.focus is played on the capture screen, and a second one is compiled from those counts.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
host=$(rustc -vV | sed -n 's/^host: //p')
work=$root/target/pgo
merge=${LLVM_PROFDATA:-$(command -v llvm-profdata || echo "$(rustc --print sysroot)/lib/rustlib/$host/bin/llvm-profdata")}
[ -x "$merge" ] || {
    echo "llvm-profdata is missing: run rustup component add llvm-tools, or set LLVM_PROFDATA" >&2
    exit 2
}

# With a target named, build scripts and macros are left out of the flags.
build() { RUSTFLAGS=$1 cargo build --release --locked --target "$host" ${JOBS:+-j "$JOBS"} -p focus; }

mkdir -p "$work"
rm -rf "$work/raw"
build "-Cprofile-generate=$work/raw"
FOCUS_BIN=$root/target/$host/release/focus FOCUS_SHOT_DIR=$work/shots \
    FOCUS_CACHE_DIR=$work/cache FOCUS_DATA_DIR=$work/data tools/shot.sh tools/pgo.focus
"$merge" merge -o "$work/new.profdata" "$work"/raw/*.profraw
# Cargo compiles again for another path, not for another content of the same file.
profile=$work/$(sha256sum "$work/new.profdata" | cut -c1-16).profdata
mv "$work/new.profdata" "$profile"
build "-Cprofile-use=$profile"
mkdir -p target/release
cp "target/$host/release/focus" target/release/focus.new
mv target/release/focus.new target/release/focus
echo "target/release/focus is built from $profile"
