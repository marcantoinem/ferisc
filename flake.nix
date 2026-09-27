{
  description = "Spade and Vivado for PYNQ-Z2";

  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";

  outputs =
    { nixpkgs, ... }:
    let
      pkgs = import nixpkgs {
        system = "x86_64-linux";
        config.allowUnfree = true;
      };
    in
    {
      devShells.x86_64-linux.default = pkgs.mkShell {
        name = "spade-vivado";

        packages = with pkgs; [
          gnumake
          git
          swim
          verilator
          surfer
          ghdl
          pkg-config
          graphviz
          unzip
          nettools
        ];

        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (
          with pkgs;
          [
            zlib
            ncurses5
            ncurses
            # Surfer loads its display and OpenGL libraries at runtime.
            wayland
            libxkbcommon
            libGL
            libXext
            libX11
            libXrender
            libXtst
            libXi
            libXft
            libxcb
            freetype
            fontconfig
            gtk2
            gtk3
            stdenv.cc.cc
          ]
        );

        shellHook = ''
          export PATH="$HOME/vivado/2025.1/Vivado/bin:$PATH"
        '';
      };
    };
}
