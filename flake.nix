{
  description = "Opens your Markdown notes and Obsidian vaults in a native application, drawn without a web view";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.callPackage ./nix/blood-shell.nix { };
      focus = pkgs.callPackage ./nix/package.nix { inherit shell; };
      program = name: about: {
        type = "app";
        program = "${focus}/bin/${name}";
        meta.description = about;
      };
    in
    {
      packages.${system} = {
        default = focus;
        inherit focus;
      };

      apps.${system} = {
        default = program "focus" "Open the Focus notes application";
        focus-mcp = program "focus-mcp" "Serve a vault to an agent over the Model Context Protocol";
      };

      overlays.default = final: _prev: { focus-notes = final.callPackage ./nix/package.nix { }; };

      devShells.${system} = {
        default = shell;
        blood = shell;
        windows = pkgs.callPackage ./nix/windows-shell.nix { };
        software = shell.overrideAttrs {
          VK_DRIVER_FILES = "${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.x86_64.json";
          FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.noto-fonts-cjk-sans ]; };
        };
      };

      formatter.${system} = pkgs.nixfmt-tree;
    };
}
