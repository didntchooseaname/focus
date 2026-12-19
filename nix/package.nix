# focus and focus-mcp, built with crane: the dependencies are a derivation of
# their own, built again only when Cargo.lock or a manifest changes, so a change
# to the code compiles the workspace's crates alone.
{
  lib,
  craneLib,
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
  manifest = lib.importTOML ../Cargo.toml;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.difference ../. (
      lib.fileset.unions (
        map lib.fileset.maybeMissing [
          ../.github
          ../README.md
          ../media
          ../nix
          ../flake.nix
          ../flake.lock
        ]
      )
    );
  };

  # gpui and its renderers are patched copies in vendor/ ([patch.crates-io]).
  # Path crates are emptied in crane's dummy source like the workspace's own,
  # so they would compile again with every change to the code: kept whole,
  # they compile once with the other dependencies.
  vendored = lib.fileset.toSource {
    root = ../vendor;
    fileset = ../vendor;
  };

  commonArgs = {
    inherit src;
    pname = "focus";
    inherit (manifest.workspace.package) version;
    strictDeps = true;
    cargoExtraArgs = "--locked --package focus --package focus-mcp";

    nativeBuildInputs = [ pkg-config ];
    buildInputs = [
      aws-lc
      fontconfig
      freetype
      libxcb
      libxkbcommon
      wayland
    ];
  };

  # Built for the package only (crane would also check the dependencies and
  # build their tests): clippy compiles what it needs on top.
  cargoArtifacts = craneLib.buildDepsOnly (
    removeAttrs commonArgs [ "src" ]
    // {
      doCheck = false;
      buildPhaseCargoCommand = "cargoWithProfile build ${commonArgs.cargoExtraArgs}";
      dummySrc = craneLib.mkDummySrc {
        inherit src;
        extraDummyScript = ''
          rm -rf $out/vendor
          cp -r --no-preserve=mode ${vendored} $out/vendor
        '';
      };
    }
  );
in
craneLib.buildPackage (
  commonArgs
  // {
    inherit cargoArtifacts;
    doCheck = false;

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

    passthru.checks = {
      clippy = craneLib.cargoClippy (
        commonArgs
        // {
          inherit cargoArtifacts;
          cargoClippyExtraArgs = "--all-targets -- --deny warnings";
        }
      );
      fmt = craneLib.cargoFmt {
        inherit (commonArgs) src pname version;
        cargoExtraArgs = "--all";
      };
    };

    meta = {
      description = "Opens your Markdown notes and Obsidian vaults in a native application, drawn without a web view";
      homepage = "https://github.com/didntchooseaname/focus";
      license = lib.licenses.agpl3Plus;
      mainProgram = "focus";
      platforms = [ "x86_64-linux" ];
    };
  }
)
