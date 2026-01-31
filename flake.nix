{
  inputs = {
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url  = "github:numtide/flake-utils";
    nixpkgs.url      = "github:NixOS/nixpkgs/nixpkgs-unstable";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs     = import nixpkgs { inherit system overlays; };

        nightly  = pkgs.rust-bin.nightly.latest.default;
        platform = pkgs.makeRustPlatform {
          cargo = nightly;
          rustc = nightly;
        };

        m        = (pkgs.lib.importTOML ./Cargo.toml).package;
      in {
        packages.default = platform.buildRustPackage {
          cargoLock.lockFile = ./Cargo.lock;

          version            = m.version;
          name               = m.name;
          src                = self;
        };
      });
}
