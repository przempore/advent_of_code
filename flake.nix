{
  inputs = {
    nixpkgs-unstable.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    nixpkgs.url = "github:cachix/devenv-nixpkgs/rolling";
    systems.url = "github:nix-systems/default";
    devenv.url = "github:cachix/devenv";
    devenv.inputs.nixpkgs.follows = "nixpkgs";
    fenix.url = "github:nix-community/fenix";
    fenix.inputs = { nixpkgs.follows = "nixpkgs"; };
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs = { nixpkgs.follows = "nixpkgs"; };
  };


  nixConfig = {
    extra-trusted-public-keys = "devenv.cachix.org-1:w1cLUi8dv3hnoSPGAuibQv+f9TZLr6cv/Hm9XgU50cw=";
    extra-substituters = "https://devenv.cachix.org";
  };

  outputs = { self, nixpkgs, devenv, nixpkgs-unstable, systems, ... } @ inputs:
    let
      forEachSystem = nixpkgs.lib.genAttrs (import systems);
    in
    {
      packages = forEachSystem (system: {
        devenv-up = self.devShells.${system}.default.config.procfileScript;
        devenv-test = self.devShells.${system}.default.config.test;
      });

      devShells = forEachSystem
        (system:
          let
            pkgs = nixpkgs.legacyPackages.${system};
            pkgs-unstable = nixpkgs-unstable.legacyPackages.${system};

            rustModule = {
              languages.rust = {
                enable = true;
                channel = "nightly";
                components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "miri" ];
              };

              enterShell = ''
                cargo version
              '';
            };

            cppModule = {
              packages = [
                # pkgs-unstable.gcc14
                pkgs.gcc
                pkgs.ninja
                pkgs.clang-tools
                pkgs.cmake
                pkgs.fmt
                pkgs.gtest
              ];

              enterShell = ''
                gcc --version
                echo "ninja version $(ninja --version)"
                cmake --version
              '';
            };
          in
          {
            default = devenv.lib.mkShell {
              inherit inputs pkgs;
              modules = [ rustModule cppModule ];
            };

            rust = devenv.lib.mkShell {
              inherit inputs pkgs;
              modules = [ rustModule ];
            };

            cpp = devenv.lib.mkShell {
              inherit inputs pkgs;
              modules = [ cppModule ];
            };
          });
    };
}
