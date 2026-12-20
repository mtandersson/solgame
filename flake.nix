{
  description = "Development tools for Solgame on Linux";
  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";

  outputs = { nixpkgs, ... }: {
    devShells = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ] (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        desktopLibs = with pkgs; [
          libglvnd libx11 libxi libxcursor libxkbcommon wayland alsa-lib
        ];
      in
      {
        default = pkgs.mkShell {
          packages = with pkgs; [ cargo rustc rustfmt clippy pkg-config alsa-utils xdotool xorg-server ];
          buildInputs = desktopLibs;
          # Some window-system and graphics libraries are loaded at runtime.
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath desktopLibs;
        };
      }
    );
  };
}
