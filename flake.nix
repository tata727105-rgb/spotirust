{
  description = "Spotirust — independent native Spotify client";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
      pkgsFor = system: nixpkgs.legacyPackages.${system};
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;

      spotirustFor = system:
        let
          pkgs = pkgsFor system;
          inherit (pkgs) lib;
          runtimeLibs = with pkgs; [
            alsa-lib
            fontconfig
            freetype
            libGL
            libX11
            libXcursor
            libXi
            libXinerama
            libXrandr
            libxkbcommon
            openssl
            vulkan-loader
            wayland
            zlib
            zstd
          ];
        in
        pkgs.rustPlatform.buildRustPackage {
          pname = "spotirust";
          inherit version;
          src = self;

          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "--workspace" ];
          doCheck = false;
          # The build has no repository to ask.
          env.SPOTIRUST_COMMIT = self.shortRev or self.dirtyShortRev or "";

          nativeBuildInputs = with pkgs; [
            pkg-config
            makeWrapper
          ];
          buildInputs = with pkgs; [
            alsa-lib
            fontconfig
            freetype
            libGL
            libX11
            libxkbcommon
            openssl
            vulkan-loader
            wayland
            zlib
            zstd
          ];

          postInstall = ''
            install -Dm644 assets/macos/Spotirust.icon/Assets/spotirust.png \
              $out/share/icons/hicolor/512x512/apps/io.github.tata727105.Spotirust.png
            install -Dm644 packaging/linux/io.github.tata727105.Spotirust.desktop \
              $out/share/applications/io.github.tata727105.Spotirust.desktop
            install -Dm644 packaging/linux/io.github.tata727105.Spotirust.metainfo.xml \
              $out/share/metainfo/io.github.tata727105.Spotirust.metainfo.xml

            wrapProgram $out/bin/Spotirust \
              --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath runtimeLibs}
          '';

          meta = with lib; {
            description = "Independent native Spotify client with a Liquid Glass UI";
            homepage = "https://github.com/tata727105-rgb/spotirust";
            license = with licenses; [ mit cc-by-nc-sa-40 ];
            platforms = platforms.linux;
            mainProgram = "Spotirust";
          };
        };
    in
    {
      packages = forAllSystems (system:
        let spotirust = spotirustFor system;
        in {
          default = spotirust;
          inherit spotirust;
        });

      apps = forAllSystems (system:
        let spotirust = spotirustFor system;
        in {
          default = {
            type = "app";
            program = "${spotirust}/bin/Spotirust";
          };
        });

      devShells = forAllSystems (system:
        let
          pkgs = pkgsFor system;
          spotirust = spotirustFor system;
        in {
          default = pkgs.mkShell {
            inputsFrom = [ spotirust ];
          };
        });

      overlays.default = final: prev: {
        spotirust = spotirustFor final.stdenv.hostPlatform.system;
      };
    };
}
