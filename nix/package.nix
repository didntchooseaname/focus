{
  lib,
  stdenvNoCC,
  fetchurl,
  callPackage,
  cacert,
  bubblewrap,
  git,
  glibc,
  shell ? callPackage ./blood-shell.nix { },
}:

let
  written = lib.splitString "\"" (builtins.readFile ../blood/focus/app/version.blood);
  version = builtins.elemAt written 1;
  bloodVersion = "0.0.30";
  toolchain = stdenvNoCC.mkDerivation {
    pname = "blood";
    version = bloodVersion;
    src = fetchurl {
      url = "https://github.com/anomalyco/blood/releases/download/v${bloodVersion}/blood-${bloodVersion}-linux-x86_64.tar.gz";
      hash = "sha256-Y0cJpd89zqC2kirW1IxCbP6SmH8UV8ShPmeKtJFc8as=";
    };
    sourceRoot = ".";
    dontConfigure = true;
    dontBuild = true;
    dontFixup = true;
    installPhase = ''
      root=$(dirname "$(find "$NIX_BUILD_TOP" -name std-store -type d | head -n 1)")
      cp -r "$root" $out
    '';
  };
  home = ''
    export HOME=$NIX_BUILD_TOP/home
    mkdir -p "$HOME/.blood/toolchains" "$HOME/.blood/bin"
    cp -r --no-preserve=ownership ${toolchain} "$HOME/.blood/toolchains/v${bloodVersion}"
    chmod -R u+w "$HOME/.blood"
    ln -s "../toolchains/v${bloodVersion}/blood" "$HOME/.blood/bin/blood"
    export BLOOD_PKG_CACHE=$NIX_BUILD_TOP/packages
    blood() {
      bwrap --tmpfs / --ro-bind /nix /nix --ro-bind /bin /bin --ro-bind /etc /etc --bind /proc /proc \
        --dev-bind /dev /dev --bind "$NIX_BUILD_TOP" "$NIX_BUILD_TOP" --tmpfs /tmp \
        --ro-bind ${glibc}/lib/ld-linux-x86-64.so.2 /lib64/ld-linux-x86-64.so.2 \
        "$HOME/.blood/bin/blood" "$@"
    }
  '';
  packages = stdenvNoCC.mkDerivation {
    name = "focus-blood-packages";
    src = lib.fileset.toSource {
      root = ../blood;
      fileset = lib.fileset.unions [
        ../blood/workspace.blood
        ../blood/package.lock
        (lib.fileset.fileFilter (file: file.name == "package.blood") ../blood)
      ];
    };
    nativeBuildInputs = [
      bubblewrap
      cacert
      git
    ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      ${home}
      blood pkg fetch
    '';
    installPhase = ''
      rm -rf "$BLOOD_PKG_CACHE/git" "$BLOOD_PKG_CACHE/ffi-symbols"
      find "$BLOOD_PKG_CACHE" -name '*.lock' -type f -delete
      cp -r "$BLOOD_PKG_CACHE" $out
    '';
    outputHashMode = "recursive";
    outputHashAlgo = "sha256";
    outputHash = "sha256-7NFd+xBZS6wXx8gctul2gKHoxxUA/82iceys9LojDXw=";
  };
in
stdenvNoCC.mkDerivation {
  pname = "focus";
  inherit version;
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../LICENSE
      ../NOTICE
      ../README.md
      ../assets
      ../blood
      ../fixtures
      ../focus.desktop
      ../locales
      ../tools
    ];
  };
  nativeBuildInputs = shell.nativeBuildInputs ++ [ bubblewrap ];
  inherit (shell)
    BLOOD_CC
    CLANG_NO_DEFAULT_CONFIG
    WGPU_NATIVE_LIB
    VULKAN_LOADER_LIB
    WAYLAND_PROTOCOLS
    ;
  dontConfigure = true;
  dontFixup = true;
  buildPhase = ''
    ${home}
    patchShebangs tools
    cp -r ${packages} "$BLOOD_PKG_CACHE"
    chmod -R u+w "$BLOOD_PKG_CACHE"
    export BLOOD_OFFLINE=1 BLOOD_JOBS=$NIX_BUILD_CORES
    mkdir "$NIX_BUILD_TOP/programs"
    (
      cd blood
      blood build focus/app --symbols -o "$NIX_BUILD_TOP/programs/focus"
      blood build focus/mcp --symbols -o "$NIX_BUILD_TOP/programs/focus-mcp"
    )
    FOCUS_PROGRAMS=$NIX_BUILD_TOP/programs tools/build.sh "$NIX_BUILD_TOP/tree"
  '';
  installPhase = "cp -r $NIX_BUILD_TOP/tree $out";
  passthru = { inherit toolchain packages; };
  meta = {
    description = "Opens your Markdown notes and Obsidian vaults in a native application, drawn without a web view";
    homepage = "https://github.com/didntchooseaname/focus";
    license = lib.licenses.agpl3Plus;
    mainProgram = "focus";
    platforms = [ "x86_64-linux" ];
  };
}
