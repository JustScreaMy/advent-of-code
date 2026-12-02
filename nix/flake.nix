{
  description = "Flake for rust development";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      supportedSystems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAllSystems = nixpkgs.lib.genAttrs supportedSystems;

      rustChannel = "stable";
    in
    {
      devShells = forAllSystems (system:
        let
          overlays = [ (import rust-overlay) ];
          pkgs = import nixpkgs { inherit system overlays; };
          nativeDeps = with pkgs; [ pkg-config openssl zlib libyaml ];
          libPath = pkgs.lib.makeLibraryPath (nativeDeps ++ [ pkgs.stdenv.cc.cc.lib ]);
        in
        rec {
          rust = pkgs.mkShell {
            packages = [
              (pkgs.rust-bin.${rustChannel}.latest.default.override {
                extensions = [ "rust-src" "rust-analyzer" ];
              })
            ] ++ nativeDeps;
          };

          python = pkgs.mkShell {
            packages = [ pkgs.python313 pkgs.uv ] ++ nativeDeps;
            env = {
              UV_PYTHON = "${pkgs.python313}/bin/python";
              UV_PYTHON_DOWNLOADS = "never";
            };
            shellHook = ''
              export LD_LIBRARY_PATH="${libPath}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
              export UV_PROJECT_ENVIRONMENT="$PWD/.venv"
            '';
          };

          ruby = pkgs.mkShell {
            packages = [ pkgs.ruby_3_4 pkgs.bundler ] ++ nativeDeps;
            shellHook = ''
              export GEM_HOME="$PWD/.gems"
              export PATH="$GEM_HOME/bin:$PATH"
            '';
          };

          default = rust;
        });
    };
}
