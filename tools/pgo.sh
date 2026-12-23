#!/usr/bin/env bash
# Builds target/release/focus laid out for its use: a first build counts the code that runs while
# tools/pgo.focus is played on the capture screen, and a second one is compiled from those counts.
# With a profile already taken as its argument, only the second build is made.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
host=$(rustc -vV | sed -n 's/^host: //p')
work=$root/target/pgo
profile=${1:+$(realpath "$1")}
mkdir -p "$work" target/release

# A Nix shell offers its own aws-lc, which the app would then look for in the store.
export AWS_LC_SYS_USE_SYSTEM=0

# build <flags> <file>. With a target named, build scripts and macros are left out of the flags.
build() {
    RUSTFLAGS=$1 cargo build --release --locked --target "$host" ${JOBS:+-j "$JOBS"} -p focus
    cp "target/$host/release/focus" "$2.new"
    # Linked in a Nix shell, it would only start there: the menu finds neither Wayland nor Vulkan.
    case $(readelf -l "$2.new") in
    *interpreter:\ /nix/store/*)
        patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 --remove-rpath "$2.new"
        ;;
    esac
    mv "$2.new" "$2"
}

if [ -z "$profile" ]; then
    merge=${LLVM_PROFDATA:-$(command -v llvm-profdata || echo "$(rustc --print sysroot)/lib/rustlib/$host/bin/llvm-profdata")}
    [ -x "$merge" ] || {
        echo "llvm-profdata is missing: run rustup component add llvm-tools, or set LLVM_PROFDATA" >&2
        exit 2
    }
    rm -rf "$work/raw"
    build "-Cprofile-generate=$work/raw" "$work/focus-counting"
    FOCUS_BIN=$work/focus-counting FOCUS_SHOT_DIR=$work/shots FOCUS_CACHE_DIR=$work/cache \
        FOCUS_DATA_DIR=$work/data tools/shot.sh tools/pgo.focus
    "$merge" merge -o "$work/new.profdata" "$work"/raw/*.profraw
    # Cargo compiles again for another path, not for another content of the same file.
    profile=$work/$(sha256sum "$work/new.profdata" | cut -c1-16).profdata
    mv "$work/new.profdata" "$profile"
fi
build "-Cprofile-use=$profile" target/release/focus
echo "target/release/focus is built from $profile"
