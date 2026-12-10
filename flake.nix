{
  description = "Opens your Markdown notes and Obsidian vaults in a native application, drawn without a web view";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      focus = pkgs.callPackage ./nix/package.nix { src = self; };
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
        focus-notes = final.callPackage ./nix/package.nix { src = self; };
      };
    };
}
