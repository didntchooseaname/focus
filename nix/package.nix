{
  lib,
  src,
  rustPlatform,
  pkg-config,
  aws-lc,
  fontconfig,
  freetype,
  libxcb,
  libxkbcommon,
  wayland,
  vulkan-loader,
}:

let
  manifest = builtins.fromTOML (builtins.readFile (src + "/Cargo.toml"));
in
rustPlatform.buildRustPackage {
  pname = "focus";
  version = manifest.workspace.package.version;
  inherit src;

  cargoLock.lockFile = src + "/Cargo.lock";
  cargoBuildFlags = [
    "--package"
    "focus"
    "--package"
    "focus-mcp"
  ];
  doCheck = false;

  nativeBuildInputs = [ pkg-config ];
  buildInputs = [
    aws-lc
    fontconfig
    freetype
    libxcb
    libxkbcommon
    wayland
  ];

  postInstall = ''
    install -Dm644 focus.desktop $out/share/applications/focus.desktop
    install -Dm644 assets/icons/focus.png $out/share/icons/hicolor/256x256/apps/focus.png
  '';

  postFixup = ''
    patchelf --add-rpath ${
      lib.makeLibraryPath [
        fontconfig
        libxkbcommon
        vulkan-loader
        wayland
      ]
    } $out/bin/focus
  '';

  meta = {
    description = "Opens your Markdown notes and Obsidian vaults in a native application, drawn without a web view";
    homepage = "https://github.com/didntchooseaname/focus";
    license = lib.licenses.agpl3Plus;
    mainProgram = "focus";
    platforms = [ "x86_64-linux" ];
  };
}
