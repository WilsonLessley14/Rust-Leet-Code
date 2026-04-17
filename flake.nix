{
  description = "rlc — daily LeetCode practice in Rust with level-calibrated AI review";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
  };

  outputs = inputs @ { flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [ "x86_64-linux" "aarch64-darwin" ];

      perSystem = { pkgs, system, self', ... }: {
        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "rlc";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;

          meta = {
            description = "Daily LeetCode practice in Rust with level-calibrated AI review";
            license = pkgs.lib.licenses.mit;
            mainProgram = "rlc";
          };
        };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            rust-analyzer
            rustfmt
            clippy
          ];
        };
      };

      flake = {
        nixosModules.default = { config, lib, pkgs, ... }:
          let
            cfg = config.programs.rlc;
            system = pkgs.stdenv.hostPlatform.system;
          in
          {
            options.programs.rlc = {
              enable = lib.mkEnableOption "rlc - daily LeetCode practice in Rust";
              package = lib.mkOption {
                type = lib.types.package;
                default = inputs.self.packages.${system}.default;
                description = "Which rlc build to install.";
              };
            };

            config = lib.mkIf cfg.enable {
              environment.systemPackages = [ cfg.package ];
            };
          };
      };
    };
}
