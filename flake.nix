{
  description = "CLI Apps For Showing Schedule Prayer in Indonesia";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
  };

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      manifest = nixpkgs.lib.importTOML ./Cargo.toml;
      version = manifest.package.version;
      src = nixpkgs.lib.cleanSource ./.;
    in
    {
      packages.${system}.default = pkgs.callPackage ./nix/packages.nix { inherit version src; };

      devShells.${system}.default = pkgs.callPackage ./nix/devshells.nix { };
      homeModules.default = import ./nix/home-module.nix {
        shltPkgs = self.packages.${system}.default;
      };
    };
}
