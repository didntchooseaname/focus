#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
kind=${1:?usage: tools/package.sh archive|appimage [TREE]}
tree=$(realpath -m "${2:-$root/target/focus}")
case $kind in archive | appimage) ;; *) echo "unknown kind: $kind" >&2; exit 2 ;; esac
if [ -z "${WGPU_NATIVE_LIB:-}" ]; then
    mkdir -p "$root/target"
    exec nix develop "$root" --profile "$root/target/shell" --command "${BASH_SOURCE[0]}" "$kind" "$tree"
fi
[ -x "$tree/bin/focus" ] || { echo "$tree is not built: run tools/build.sh first" >&2; exit 1; }

WGPU_URL=https://github.com/gfx-rs/wgpu-native/releases/download/v29.0.1.1/wgpu-linux-x86_64-release.zip
WGPU_SUM=95a4d90c071005a98d03eab348beaa6b07e16eb00d1dcdb9f8348f75eb97ec5a
TOOL_URL=https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
TOOL_SUM=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
RUNTIME_URL=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
RUNTIME_SUM=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
LOADER=/lib64/ld-linux-x86-64.so.2
GLIBC=2.34

parts=$root/target/parts dist=$root/dist
mkdir -p "$parts" "$dist"
has_sum() { echo "$2  $1" | sha256sum --check --status; }
fetch() {
    local file=${3:-$parts/$(basename "$1")}
    if [ -z "${3:-}" ] && ! { [ -f "$file" ] && has_sum "$file" "$2"; }; then
        rm -f "$file"
        curl --fail --silent --show-error --location --retry 5 --retry-all-errors --output "$file.part" "$1" || { rm -f "$file.part"; return 1; }
        has_sum "$file.part" "$2" || { rm -f "$file.part"; echo "$1 is not the file that was chosen" >&2; return 1; }
        mv "$file.part" "$file"
    fi
    has_sum "$file" "$2" || { echo "$file is not the one that was chosen" >&2; return 1; }
    echo "$file"
}

version=$("$root/tools/release.py" version)
name=focus-$version-linux-x86_64
work=$(mktemp -d "$root/target/package.XXXXXX")
trap 'rm -rf "$work"' EXIT
out=$work/$name
cp -r "$tree" "$out"
rm -rf "$out/lib/roots"
echo "$version" > "$out/share/focus/version"

zip=$(fetch "$WGPU_URL" "$WGPU_SUM" "${WGPU_NATIVE_ZIP:-}")
python3 -I - "$zip" "$out/lib/libwgpu_native.so" <<'P'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1]) as archive, open(sys.argv[2], "wb") as out:
    out.write(archive.read("lib/libwgpu_native.so"))
P
chmod 0755 "$out/lib/libwgpu_native.so"
for program in "$out"/bin/*; do
    patchelf --set-interpreter "$LOADER" --set-rpath '$ORIGIN/../lib' "$program"
done

for file in "$out"/bin/* "$out"/lib/*; do
    dynamic=$(patchelf --print-rpath "$file"; patchelf --print-interpreter "$file" 2>/dev/null || true)
    if grep -q /nix/store <<< "$dynamic"; then echo "$file still leads to /nix/store" >&2; exit 1; fi
    if grep -aq "$HOME/" "$file"; then echo "$file has the path of a folder of this machine" >&2; exit 1; fi
    asked=$({ grep -aoE 'GLIBC_2\.[0-9]+' "$file" || true; } | sed 's/GLIBC_//' | sort -Vu | tail -n 1)
    if [ "$(printf '%s\n' "$asked" "$GLIBC" | sort -V | tail -n 1)" != "$GLIBC" ]; then
        echo "$file asks for glibc $asked, and $GLIBC is the latest that is promised" >&2
        exit 1
    fi
    echo "$(basename "$file"): glibc ${asked:-any}"
done
stamp=${SOURCE_DATE_EPOCH:-$(git -C "$root" log -1 --format=%ct)}

case $kind in
archive)
    install -m 0755 "$root/install-desktop.sh" "$out/install-desktop.sh"
    (cd "$out" && touch share/focus/files && find . -type f -printf '%P\n' | LC_ALL=C sort > "$work/files" && mv "$work/files" share/focus/files)
    chmod 0644 "$out/share/focus/files"
    tar --create --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$stamp" --mode=u=rwX,go=rX \
        --directory "$work" "$name" | gzip -n -9 > "$dist/$name.tar.gz"
    echo "$dist/$name.tar.gz"
    ;;
appimage)
    app=$work/AppDir
    mkdir -p "$app"
    mv "$out" "$app/usr"
    cat > "$app/AppRun" <<'RUN'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
program=focus
if [ "${1:-}" = --mcp ]; then program=focus-mcp; shift; fi
exec "$here/usr/bin/$program" "$@"
RUN
    chmod 0755 "$app/AppRun"
    ln -s usr/share/applications/focus.desktop "$app/focus.desktop"
    ln -s usr/share/icons/hicolor/256x256/apps/focus.png "$app/focus.png"
    ln -s focus.png "$app/.DirIcon"
    tool=$(fetch "$TOOL_URL" "$TOOL_SUM" "${APPIMAGETOOL:-}")
    runtime=$(fetch "$RUNTIME_URL" "$RUNTIME_SUM" "${APPIMAGE_RUNTIME:-}")
    chmod 0755 "$tool"
    ARCH=x86_64 SOURCE_DATE_EPOCH=$stamp "$tool" --appimage-extract-and-run --no-appstream \
        --runtime-file "$runtime" "$app" "$dist/Focus-$version-x86_64.AppImage"
    echo "$dist/Focus-$version-x86_64.AppImage"
    ;;
esac
