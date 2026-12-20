{
  description = "Luminous Networking development environment";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      devShells = forAllSystems (system:
        let pkgs = import nixpkgs { inherit system; };
        in {
          default = pkgs.mkShell {
            packages = with pkgs; [
              cargo
              rustc
              rustfmt
              clippy
              git
              python3
              pkg-config
            ];
            RUST_BACKTRACE = "1";
            shellHook = ''
              echo "Luminous Networking development shell"
              echo "Run: cargo fmt --all -- --check && cargo test --workspace --offline"
            '';
          };
        });
    };
}
