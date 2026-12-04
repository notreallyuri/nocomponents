{
  description = "cargo nocli: adds nocomponents' styled layer to a Leptos project as source you own";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      manifest = (lib.importTOML ./cli/Cargo.toml).package;
    in
    {
      packages = forAllSystems (pkgs: rec {
        default = cargo-nocli;

        cargo-nocli = pkgs.rustPlatform.buildRustPackage {
          pname = "cargo-nocli";
          inherit (manifest) version;

          # Cargo loads every workspace member to build one, so the others contribute a manifest
          # and an entry point. Leaving the rest out keeps a docs edit from rebuilding the CLI.
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./cli
              ./src/lib.rs
              ./core/Cargo.toml
              ./core/src/lib.rs
              ./docs/Cargo.toml
              ./docs/src/main.rs
            ];
          };

          # The lock is the workspace's, and `docs` has a git dependency: fetched by its locked
          # revision, so there is no hash here to update when it moves.
          cargoLock = {
            lockFile = ./Cargo.lock;
            allowBuiltinFetchGit = true;
          };

          # nixpkgs has `aws-lc-sys`, which reqwest's TLS is built on, link a system AWS-LC instead
          # of compiling its own.
          nativeBuildInputs = [ pkgs.pkg-config ];
          buildInputs = [ pkgs.aws-lc ];

          cargoBuildFlags = [ "--package=${manifest.name}" ];
          cargoTestFlags = [ "--package=${manifest.name}" ];

          meta = {
            inherit (manifest) description homepage;
            license = lib.licenses.asl20;
            mainProgram = "cargo-nocli";
          };
        };
      });

      checks = forAllSystems (pkgs: {
        inherit (self.packages.${pkgs.stdenv.hostPlatform.system}) cargo-nocli;
      });
    };
}
