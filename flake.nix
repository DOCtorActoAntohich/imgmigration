{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [
          (import rust-overlay)
        ];
        pkgs = import nixpkgs { inherit system overlays; };

        rust-stable = pkgs.rust-bin.stable."1.91.0";
        rust = {
          dev = rust-stable.minimal.override {
            extensions = [
              "rustfmt"
              "clippy"
              "rust-analyzer"
              "rust-src"
            ];
          };
          build = rust-stable.minimal;
        };
      in
      {
        devShells = {
          default = pkgs.mkShell {
            packages = [ rust.dev ];
          };
        };

        packages = {
          default = pkgs.callPackage ./nix/imgmigration.nix { rust-toolchain = rust.build; };
        };
      }
    ); # outputs.
}
