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
        in
        let
          rust = pkgs.mkShell {
            buildInputs = with pkgs; [
              (rust-bin.${rustChannel}.latest.default.override {
                extensions = [ "rust-src" "rust-analyzer" ];
              })
            ];
          };
          python = pkgs.mkShell { buildInputs = [ pkgs.python313 pkgs.uv ]; };
          ruby = pkgs.mkShell { buildInputs = [ pkgs.ruby_3_4 ]; };
        in
        {
          inherit rust python ruby;
          default = rust;
        });
    };
}
