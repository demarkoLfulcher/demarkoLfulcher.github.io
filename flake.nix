{
  description = "Tools for building demarkolfulcher.github.io";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs = { nixpkgs, ... }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];
      forAll = f: nixpkgs.lib.genAttrs systems (s: f nixpkgs.legacyPackages.${s});
    in {
      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            lld # links the WebAssembly module
            wasm-bindgen-cli # its version must equal the wasm-bindgen version in Cargo.toml
            binaryen # wasm-opt, which shrinks the module
            ffmpeg # converts videos for `cargo site add-media`
            (texliveSmall.withPackages (ps: with ps; [ standalone dvisvgm pgfplots tikz-cd ]))
          ];
        };
      });
    };
}
