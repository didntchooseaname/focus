#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
tree=$(realpath -m "${1:-$root/target/focus}")
if [ -z "${WGPU_NATIVE_LIB:-}" ]; then
    mkdir -p "$root/target"
    exec nix develop "$root" --profile "$root/target/shell" --command "${BASH_SOURCE[0]}" "$tree"
fi
if [ -e "$tree" ] && [ ! -x "$tree/bin/focus" ] && [ -n "$(ls -A "$tree")" ]; then
    echo "$tree holds something else: name an empty folder or a new one" >&2
    exit 2
fi
new=$tree.new
rm -rf "$new"
trap 'rm -rf "$new"' EXIT
mkdir -p "$new/bin" "$new/lib"
[ -n "${FOCUS_PROGRAMS:-}" ] || "$root/tools/fetch.sh"

for program in focus:focus/app focus-mcp:focus/mcp; do
    name=${program%%:*}
    if [ -n "${FOCUS_PROGRAMS:-}" ]; then
        install -m 0755 "$FOCUS_PROGRAMS/$name" "$new/bin/$name"
    else
        (cd "$root/blood" && BLOOD_JOBS=${BLOOD_JOBS:-4} blood build "${program#*:}" --symbols -o "$new/bin/$name")
    fi
    llvm-strip --strip-debug "$new/bin/$name"
    patchelf --shrink-rpath "$new/bin/$name"
    patchelf --set-rpath "\$ORIGIN/../lib:$(patchelf --print-rpath "$new/bin/$name")" "$new/bin/$name"
done
install -m 0755 "$WGPU_NATIVE_LIB/libwgpu_native.so" "$new/lib/libwgpu_native.so"
patchelf --add-rpath "$VULKAN_LOADER_LIB" "$new/lib/libwgpu_native.so"

share=$new/share doc=$new/share/doc/focus
mkdir -p "$share/focus/assets"
cp -r "$root/assets/fonts" "$root/assets/icons" "$share/focus/assets/"
install -D -m 0644 "$root/focus.desktop" "$share/applications/focus.desktop"
install -D -m 0644 "$root/assets/icons/focus.png" "$share/icons/hicolor/256x256/apps/focus.png"
install -D -m 0644 "$root/assets/icons/focus.svg" "$share/icons/hicolor/scalable/apps/focus.svg"
install -D -m 0644 -t "$doc" "$root/LICENSE" "$root/NOTICE" "$root/README.md"
install -D -m 0644 "$root/blood/pkg/LICENSE-blood.txt" "$doc/licenses/blood.txt"
install -m 0644 "$root/tools/licenses/wgpu-native.txt" "$doc/licenses/"
install -m 0644 "$root/blood/focus/scans/jbig2/LICENSE-blood-pdf.txt" "$doc/licenses/blood-pdf.txt"
toolchain=$(dirname "$(readlink -f "$(command -v blood || echo "$HOME/.blood/bin/blood")")")
named=$(dirname "$toolchain")/v$(sed -n 's/^ *toolchain: "\(.*\)"$/\1/p' "$root/blood/workspace.blood")
[ ! -d "$named" ] || toolchain=$named
for file in THIRD-PARTY-NOTICES.md UNICODE-LICENSE.txt; do install -m 0644 "$toolchain/$file" "$doc/licenses/blood-$file"; done
find "$share" -type f -exec chmod 0644 {} +
desktop-file-validate "$share/applications/focus.desktop"

rm -rf "$tree"
mv "$new" "$tree"
trap - EXIT
echo "$tree"
