{
  description = "esther-research: a locket app";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      crane,
      ...
    }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "aarch64-linux"
        "x86_64-linux"
        "aarch64-darwin"
      ];
    in
    {
      # The app's world, the WIT it resolves against, and what it requires.
      components.esther-research = lib.fileset.toSource {
        root = ./.;
        fileset = lib.fileset.unions [
          ./world.wit
          ./deps
          ./component.toml
        ];
      };

      # `component.wasm`: the crate built for wasm32-wasip3 in release.
      packages = lib.genAttrs systems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          toolchain = (rust-overlay.lib.mkRustBin { } pkgs).stable.latest.minimal.override {
            targets = [ "wasm32-wasip3" ];
          };
          craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;
          args = {
            pname = "esther-research";
            version = "0.1.0";
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                (craneLib.fileset.commonCargoSources ./.)
                ./src/index.html
                ./world.wit
                ./deps
              ];
            };
            strictDeps = true;
            cargoExtraArgs = "--locked --target wasm32-wasip3";
            doCheck = false;
          };
        in
        {
          esther-research = craneLib.mkCargoDerivation (
            args
            // {
              cargoArtifacts = craneLib.buildDepsOnly args;
              buildPhaseCargoCommand = "cargoWithProfile build --locked --target wasm32-wasip3";
              doInstallCargoArtifacts = false;
              installPhaseCommand = ''
                install -D -m 0444 target/wasm32-wasip3/release/esther_research.wasm $out/component.wasm
              '';
            }
          );
        }
      );
    };
}
