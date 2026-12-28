{
  lib,
  mkShellNoCC,
  writeShellScriptBin,
  llvmPackages_22,
  wgpu-native,
  wayland,
  wayland-protocols,
  wayland-scanner,
  libxcb,
  libxkbcommon,
  freetype,
  harfbuzz,
  fontconfig,
  dbus,
  vulkan-loader,
  git,
  patchelf,
  desktop-file-utils,
}:

let
  libraries = [
    wgpu-native
    wayland
    libxcb
    libxkbcommon
    freetype
    harfbuzz
    fontconfig
    dbus
    vulkan-loader
  ];
  includes = [
    "${lib.getDev wgpu-native}/include"
    "${lib.getDev wayland}/include"
    "${lib.getDev libxcb}/include"
    "${lib.getDev libxkbcommon}/include"
    "${lib.getDev freetype}/include/freetype2"
    "${lib.getDev harfbuzz}/include/harfbuzz"
    "${lib.getDev fontconfig}/include"
    "${lib.getDev dbus}/include/dbus-1.0"
    "${lib.getLib dbus}/lib/dbus-1.0/include"
  ];
  llvm = llvmPackages_22.clang.override { bintools = llvmPackages_22.bintools; };
  clang = writeShellScriptBin "blood-clang" ''
    exec ${llvm}/bin/clang -Wno-unused-command-line-argument \
      ${lib.concatMapStringsSep " " (d: "-isystem ${d}") includes} \
      ${lib.concatMapStringsSep " " (l: "-L${lib.getLib l}/lib -Wl,-rpath,${lib.getLib l}/lib") libraries} \
      "$@"
  '';
in
mkShellNoCC {
  packages = [
    clang
    llvm
    llvmPackages_22.lld
    llvmPackages_22.llvm
    wayland-scanner
    git
    patchelf
    desktop-file-utils
    (lib.getBin dbus)
  ];
  BLOOD_CC = "${clang}/bin/blood-clang";
  CLANG_NO_DEFAULT_CONFIG = "1";
  WGPU_NATIVE_LIB = "${lib.getLib wgpu-native}/lib";
  VULKAN_LOADER_LIB = "${lib.getLib vulkan-loader}/lib";
  WAYLAND_PROTOCOLS = "${wayland-protocols}/share/wayland-protocols";
  LD_LIBRARY_PATH = lib.makeLibraryPath [
    vulkan-loader
    wayland
  ];
  shellHook = ''export PATH="$HOME/.blood/bin:$PATH"'';
}
