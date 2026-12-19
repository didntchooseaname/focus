{
  description = "Opens your Markdown notes and Obsidian vaults in a native application, drawn without a web view";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  inputs.rust-overlay.url = "github:oxalica/rust-overlay";
  inputs.rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
  inputs.crane.url = "github:ipetkov/crane";

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      crane,
    }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      # The latest stable Rust, with clippy and rustfmt for the checks.
      craneLibOf =
        packages:
        (crane.mkLib packages).overrideToolchain (
          p:
          (rust-overlay.lib.mkRustBin { } p).stable.latest.minimal.override {
            extensions = [
              "clippy"
              "rustfmt"
            ];
          }
        );
      craneLib = craneLibOf pkgs;
      focus = pkgs.callPackage ./nix/package.nix { inherit craneLib; };
    in
    {
      packages.${system} = {
        default = focus;
        inherit focus;
      };

      checks.${system} = {
        inherit focus;
      }
      // focus.passthru.checks;

      apps.${system} = {
        default = {
          type = "app";
          program = "${focus}/bin/focus";
          meta.description = "Open the Focus notes application";
        };
        focus-mcp = {
          type = "app";
          program = "${focus}/bin/focus-mcp";
          meta.description = "Serve a vault to an agent over the Model Context Protocol";
        };
      };

      overlays.default = final: _prev: {
        focus-notes = final.callPackage ./nix/package.nix { craneLib = craneLibOf final; };
      };

      devShells.${system}.default = craneLib.devShell {
        inputsFrom = [ focus ];
        packages = [ pkgs.rust-analyzer ];
      };

      formatter.${system} = pkgs.nixfmt-tree;
    };
}
