#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
if [ -z "${WINDOWS_CLANG:-}" ]; then
    mkdir -p "$root/target"
    exec nix develop "$root#windows" --profile "$root/target/windows-shell" --command "${BASH_SOURCE[0]}" "$@"
fi

CRT=14.44.17.14
KIT=10.0.26100
TARGET=x86_64-pc-windows-msvc
SYSTEM='advapi32|api-ms-win-[a-z0-9-]+|bcrypt|d3d12|dcomp|dwmapi|dwrite|dxgi|gdi32|imm32|kernel32|ole32|oleaut32|shell32|uiautomationcore|user32|windowscodecs|ws2_32'

parts=$root/target/windows dist=$root/dist
mkdir -p "$parts" "$dist"
version=$("$root/tools/release.py" version)
name=focus-$version-windows-x86_64
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(git -C "$root" log -1 --format=%ct)}

export WINDOWS_SDK=${FOCUS_WINDOWS_SDK:-$parts/sdk}
if [ ! -d "$WINDOWS_SDK/VC/Tools/MSVC/$CRT" ] || [ ! -d "$WINDOWS_SDK/Windows Kits/10/Include/$KIT" ]; then
    [ -z "${FOCUS_WINDOWS_SDK:-}" ] || { echo "$WINDOWS_SDK has not the SDK $KIT with the CRT $CRT" >&2; exit 1; }
    rm -rf "$WINDOWS_SDK" "$parts/sdk.new"
    xwin --accept-license --arch x86_64 --sdk-version "$KIT" --crt-version "$CRT" --http-retry 5 --cache-dir "$parts/download" \
        splat --use-winsysroot-style --preserve-ms-arch-notation --output "$parts/sdk.new"
    rm -rf "$parts/download"
    mv "$parts/sdk.new" "$WINDOWS_SDK"
fi

sizes=()
for size in 16 20 24 32 40 48 64 256; do
    rsvg-convert --width "$size" --height "$size" --output "$parts/$size.png" "$root/assets/icons/focus.svg"
    sizes+=("$parts/$size.png")
done
python3 "$root/tools/windows/icon.py" "$parts/focus.ico" "${sizes[@]}"

describe() {
    cat > "$parts/$1.rc" <<RC
1 ICON "focus.ico"
1 VERSIONINFO
FILEVERSION ${version//./,},0
PRODUCTVERSION ${version//./,},0
FILEFLAGSMASK 0x3f
FILEOS 0x40004
FILETYPE 0x1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "FileDescription", "$2"
            VALUE "FileVersion", "$version"
            VALUE "InternalName", "$1"
            VALUE "LegalCopyright", "GNU Affero General Public License, version 3 or later"
            VALUE "OriginalFilename", "$1.exe"
            VALUE "ProductName", "Focus"
            VALUE "ProductVersion", "$version"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
RC
    (cd "$parts" && llvm-rc -no-preprocess /FO "$1.res" "$1.rc")
}
describe focus "Focus"
describe focus-mcp "Focus for agents"

install -m 0755 "$root/tools/windows/cc" "$root/tools/windows/resources.py" "$parts/"
out=$parts/$name
rm -rf "$out"
mkdir -p "$out/licenses"
"$root/tools/fetch.sh"
for program in focus:focus/app focus-mcp:focus/mcp; do
    (cd "$root/blood" && BLOOD_CC=$parts/cc BLOOD_JOBS=${BLOOD_JOBS:-4} \
        blood build "${program#*:}" --release --target "$TARGET" -o "$out/${program%%:*}.exe")
done

for file in "$out"/*.exe; do
    program=$(basename "$file" .exe)
    asked=$(llvm-readobj --coff-imports "$file" | sed -n 's/^  Name: \(.*\)\.dll$/\1/Ip' | tr '[:upper:]' '[:lower:]' | sort -u)
    others=$(grep -vxE "$SYSTEM" <<< "$asked" || true)
    if [ -n "$others" ]; then echo "$program.exe asks for what Windows does not have: ${others//$'\n'/ }" >&2; exit 1; fi
    if grep -aq "$HOME/" "$file"; then echo "$program.exe has the path of a folder of this machine" >&2; exit 1; fi
    case $program in focus) wanted=IMAGE_SUBSYSTEM_WINDOWS_GUI ;; *) wanted=IMAGE_SUBSYSTEM_WINDOWS_CUI ;; esac
    llvm-readobj --file-headers "$file" | grep -q "Subsystem: $wanted" || { echo "$program.exe is not $wanted" >&2; exit 1; }
    held=$(llvm-readobj --coff-resources "$file" | sed -n 's/^  Type: \([A-Z_]*\).*/\1/p' | sort | paste -sd' ')
    [ "$held" = "GROUP_ICON ICON MANIFEST VERSIONINFO" ] || { echo "$program.exe holds other resources: $held" >&2; exit 1; }
    echo "$program.exe: $(paste -sd' ' <<< "$asked")"
done

mkdir -p "$out/assets"
cp -r "$root/assets/fonts" "$root/assets/icons" "$out/assets/"
install -m 0644 "$root/LICENSE" "$root/NOTICE" "$root/README.md" "$out/"
install -m 0644 "$root/blood/pkg/LICENSE-blood.txt" "$out/licenses/blood.txt"
install -m 0644 "$root/blood/focus/scans/jbig2/LICENSE-blood-pdf.txt" "$out/licenses/blood-pdf.txt"
toolchain=$(dirname "$(readlink -f "$(command -v blood)")")
named=$(dirname "$toolchain")/v$(sed -n 's/^ *toolchain: "\(.*\)"$/\1/p' "$root/blood/workspace.blood")
[ ! -d "$named" ] || toolchain=$named
for file in THIRD-PARTY-NOTICES.md UNICODE-LICENSE.txt; do install -m 0644 "$toolchain/$file" "$out/licenses/blood-$file"; done

python3 -I - "$out" "$dist/$name.zip" "$SOURCE_DATE_EPOCH" <<'P'
import pathlib, sys, time, zipfile
folder, out, stamp = pathlib.Path(sys.argv[1]), sys.argv[2], time.gmtime(int(sys.argv[3]))[:6]
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
    for path in sorted(path for path in folder.rglob("*") if path.is_file()):
        entry = zipfile.ZipInfo(path.relative_to(folder.parent).as_posix(), stamp)
        entry.compress_type = zipfile.ZIP_DEFLATED
        entry.external_attr = 0o100644 << 16
        archive.writestr(entry, path.read_bytes())
P
echo "$dist/$name.zip"
