{
  description = "Development tools for Solgame on Linux";
  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";

  outputs = { nixpkgs, ... }: {
    devShells = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ] (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        # Keep the compiler, Cargo, formatter and linter on the same release.
        rust = pkgs.rustPackages_1_100;
        desktopLibs = with pkgs; [
          libglvnd libx11 libxi libxcursor libxkbcommon wayland alsa-lib
          cairo pango
        ];
      in
      {
        default = pkgs.mkShell {
          packages = (with rust; [ cargo rustc rustfmt clippy ])
            ++ (with pkgs; [ pkg-config alsa-utils xdotool xorg-server lld python3 ]);
          buildInputs = desktopLibs;
          # Some window-system and graphics libraries are loaded at runtime.
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath desktopLibs;
          # For scripts/build-web.sh; nixpkgs does not ship rust-lld.
          CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "lld";
        };
      }
    );
  };
}
