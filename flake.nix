{
  description = "Rust client for the Universal Gungi Interface (UGI)";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      manifest = lib.importTOML ./Cargo.toml;

      eachSystem =
        f:
        lib.genAttrs [
          "x86_64-linux"
          "aarch64-linux"
          "x86_64-darwin"
          "aarch64-darwin"
        ] (system: f nixpkgs.legacyPackages.${system});

      # What tools/generate.sh needs.
      generators = pkgs: [
        pkgs.cargo-typify
        pkgs.jq
        pkgs.rustfmt
      ];

      # Runs cargo on the sources, with the crates of Cargo.lock.
      withCargo =
        {
          pkgs,
          rustPlatform ? pkgs.rustPlatform,
          name,
          command,
          packages ? [ ],
          install ? "touch $out",
        }:
        rustPlatform.buildRustPackage {
          inherit (manifest.package) version;
          pname = "ugi-client-${name}";
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = packages;
          buildPhase = command;
          doCheck = false;
          installPhase = install;
        };

      # The least version of Rust that Cargo.toml names. nixpkgs has only new ones, so this is the
      # official build, made to run by the same expression that starts Rust's own bootstrap.
      oldRust =
        pkgs:
        let
          version = "${manifest.package.rust-version}.0";
          platform = pkgs.stdenv.hostPlatform.rust.rustcTarget;
          toolchain = pkgs.callPackage "${nixpkgs}/pkgs/development/compilers/rust/binary.nix" {
            inherit version platform;
            versionType = "bootstrap";
            src = pkgs.fetchurl {
              url = "https://static.rust-lang.org/dist/rust-${version}-${platform}.tar.xz";
              hash =
                {
                  x86_64-unknown-linux-gnu = "sha256-b4syPtKjTM8AMWMbhdeeETPaZiCUVmvJEEMtqb06W0I=";
                  aarch64-unknown-linux-gnu = "sha256-AkkYAnw0m9I3YXqKEgfXxEYvcFSaMei/bBSwYBz9SJ4=";
                  x86_64-apple-darwin = "sha256-yGJrqBaWHmkT8Nsp/fIScG0ZOv/0Srlv5q+0MWJ6NDQ=";
                  aarch64-apple-darwin = "sha256-jBjzQSJhIdNfXNmbi7amsL3NKLpI+KwtZ0ve1pH8oxU=";
                }
                .${platform};
            };
          };
        in
        pkgs.makeRustPlatform { inherit (toolchain) rustc cargo; };
    in
    {
      # The crate as cargo packs it, and its documentation.
      packages = eachSystem (pkgs: {
        default = withCargo {
          inherit pkgs;
          name = "package";
          command = ''
            cargo package --offline --allow-dirty 2>&1 | tee package.log
            if grep "manifest has no" package.log; then exit 1; fi
            cargo doc --offline --no-deps
          '';
          install = ''
            mkdir -p $out/share/doc
            cp target/package/*.crate $out/
            cp -r target/doc $out/share/doc/ugi-client
          '';
        };
      });

      devShells = eachSystem (pkgs: {
        default = pkgs.mkShell {
          packages = generators pkgs ++ [
            pkgs.cargo
            pkgs.clippy
            pkgs.nixfmt
            pkgs.rust-analyzer
            pkgs.rustc
          ];
        };
      });

      # Run it in the repository.
      apps = eachSystem (pkgs: {
        generate = {
          type = "app";
          meta.description = "Makes the types in src/generated again";
          program = lib.getExe (
            pkgs.writeShellApplication {
              name = "generate";
              runtimeInputs = generators pkgs;
              text = "bash tools/generate.sh";
            }
          );
        };
      });

      formatter = eachSystem (
        pkgs:
        pkgs.writeShellApplication {
          name = "format";
          runtimeInputs = [
            pkgs.cargo
            pkgs.nixfmt
            pkgs.rustfmt
          ];
          text = "cargo fmt && nixfmt flake.nix";
        }
      );

      checks = eachSystem (pkgs: {
        build = self.packages.${pkgs.stdenv.hostPlatform.system}.default;

        tests = withCargo {
          inherit pkgs;
          name = "tests";
          command = "cargo test --offline";
        };

        tests-with-old-rust = withCargo {
          inherit pkgs;
          rustPlatform = oldRust pkgs;
          name = "tests-with-old-rust";
          command = "cargo test --offline";
        };

        format = withCargo {
          inherit pkgs;
          name = "format";
          packages = [
            pkgs.nixfmt
            pkgs.rustfmt
          ];
          command = "cargo fmt --check && nixfmt --check flake.nix";
        };

        lint = withCargo {
          inherit pkgs;
          name = "lint";
          packages = [ pkgs.clippy ];
          command = "cargo clippy --offline --all-targets -- --deny warnings";
        };

        docs = withCargo {
          inherit pkgs;
          name = "docs";
          command = "RUSTDOCFLAGS='--deny warnings' cargo doc --offline --no-deps --document-private-items";
        };

        generated = pkgs.runCommand "generated" { nativeBuildInputs = generators pkgs; } ''
          bash ${self}/tools/generate.sh "$PWD/mod.rs"
          diff ${self}/src/generated/mod.rs mod.rs
          touch $out
        '';

        spec = pkgs.runCommand "spec" { } ''
          cd ${self}/spec
          sha256sum --check SHA256SUMS
          # And nothing is there that has no sum.
          diff <(find . -type f ! -name SHA256SUMS | sort) <(cut -c 67- SHA256SUMS | sort)
          touch $out
        '';
      });
    };
}
