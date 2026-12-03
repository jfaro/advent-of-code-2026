{
  description = "Advent of Code 2026";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };
        shellHook = "[[ $- == *i* ]] && exec fish || true";
      in {
        packages = {
          default = import ./nix/run.nix { inherit pkgs; };
        };

        devShells.default = pkgs.mkShell {
          inherit shellHook;
          packages = with pkgs; [
            (rust-bin.selectLatestNightlyWith (toolchain: toolchain.rustfmt))
            cargo
            rustc
            clippy
            rust-analyzer
          ];
        };
      });
}
