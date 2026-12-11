{
  description = "Opens your Markdown notes and Obsidian vaults in a native application, drawn without a web view";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  inputs.rust-overlay.url = "github:oxalica/rust-overlay";
  inputs.rust-overlay.inputs.nixpkgs.follows = "nixpkgs";

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      rustPlatformOf =
        packages:
        let
          toolchain = (rust-overlay.lib.mkRustBin { } packages).stable.latest.minimal;
        in
        packages.makeRustPlatform {
          cargo = toolchain;
          rustc = toolchain;
        };
      focus = pkgs.callPackage ./nix/package.nix {
        src = self;
        rustPlatform = rustPlatformOf pkgs;
      };
    in
    {
      packages.${system} = {
        default = focus;
        inherit focus;
      };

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

      overlays.default = final: prev: {
        focus-notes = final.callPackage ./nix/package.nix {
          src = self;
          rustPlatform = rustPlatformOf final;
        };
      };
    };
}
