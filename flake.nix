{
  description = "Development tools for Solgame on Linux";
  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";

  outputs = { self, nixpkgs, ... }: {
    packages = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ] (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        # Opened when the game starts, so the build does not find them.
        libraries = with pkgs; [
          libglvnd libx11 libxi libxcursor libxkbcommon wayland alsa-lib
        ];
      in
      {
        default = pkgs.rustPackages_1_100.rustPlatform.buildRustPackage {
          pname = "solgame";
          version = (nixpkgs.lib.importTOML ./Cargo.toml).workspace.package.version;
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
          cargoLock.outputHashes."cardkit-0.1.0" = "sha256-eWNl6M4e36i7O3TYACI/nBwWh35CTP8CLRiKXoLnvpc=";
          cargoBuildFlags = [ "-p" "solgame-app" ];
          # The tests take minutes; see Development checks in the README.
          doCheck = false;
          # lld links the browser version, which the program carries.
          nativeBuildInputs = with pkgs; [ pkg-config makeWrapper python3 lld ];
          CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "lld";
          buildInputs = with pkgs; [ cairo pango ];
          postInstall = ''
            install -Dm644 linux/Solgame.desktop -t $out/share/applications
            install -Dm644 artwork/icon/solgame.svg -t $out/share/icons/hicolor/scalable/apps
            cargo metadata --offline --locked --format-version 1 \
              --filter-platform ${pkgs.stdenv.hostPlatform.rust.rustcTarget} \
              | bash scripts/install-licenses.sh "$out/share/doc/solgame" "${self.rev or ""}"
            wrapProgram $out/bin/solgame \
              --prefix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath libraries} \
              --prefix PATH : ${pkgs.lib.makeBinPath [ pkgs.alsa-utils pkgs.xorg-server ]}
          '';
        };
      }
    );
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
