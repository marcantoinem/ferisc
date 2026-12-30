{
  description = "ferisc: Spade, PYNQ-Z2, and Tiny Tapeout IHP CMOS5L";

  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";

  inputs.librelane.url = "github:librelane/librelane/3.1.0.dev8";

  nixConfig = {
    extra-substituters = [ "https://nix-cache.fossi-foundation.org" ];
    extra-trusted-public-keys = [
      "nix-cache.fossi-foundation.org:3+K59iFwXqKsL7BNu6Guy0v+uTlwsxYQxjspXzqLYQs="
    ];
  };

  outputs =
    { nixpkgs, librelane, ... }:
    let
      pkgs = import nixpkgs {
        system = "x86_64-linux";
        config.allowUnfree = true;
      };
    in
    {
      # Light shell for compiling Spade and simulating: no physical-design tools,
      # so CI does not have to build OpenROAD. `nix develop .#sim`
      devShells.x86_64-linux.sim = pkgs.mkShell {
        packages = with pkgs; [
          swim
          cargo
          rustc
          gcc
          lld # swim's Surfer plugin links for wasm
          gnumake
          git
          verilator
          iverilog
          (python313.withPackages (
            ps: with ps; [
              cocotb
              pytest
            ]
          ))
          # Formal proofs (`make formal`)
          sby
          yosys
          yices
          bitwuzla
          # Independent protocol decoders for crates/ferisc-harness/tests/sigrok.rs
          sigrok-cli
          # Outside judge of the 10BASE-T frames (crates/ferisc-harness/tests/ethernet.rs)
          wireshark-cli
        ];
        # SciPy for the community PDM decoder (crates/ferisc-harness/tests/outside_judges.rs),
        # for the Python sigrok embeds: added to its path for that decoder.
        SIGROK_SCIPY = "${pkgs.python3.withPackages (ps: [ ps.scipy ])}/${pkgs.python3.sitePackages}";
      };

      # The browser simulator (web/): emscripten and Node besides Verilator.
      # `nix develop .#web -c make -C web`
      devShells.x86_64-linux.web = pkgs.mkShell {
        packages = with pkgs; [
          cargo
          rustc
          lld
          gnumake
          verilator
          emscripten
          nodejs
          python3
        ];
      };

      devShells.x86_64-linux.default = librelane.devShells.x86_64-linux.default.override {
        extra-python-packages =
          ps: with ps; [
            chevron
            pyyaml
            gitpython
            python-frontmatter
            mistune
            cairosvg
            matplotlib
            configupdater
            requests
            gdstk
            cocotb
          ];
        extra-packages = map pkgs.lib.hiPrio (
          with pkgs;
          [
            # The support tools use this executable name for their port check.
            (writeShellScriptBin "yowasp-yosys" ''
              exec yosys "$@"
            '')
            gnumake
            git
            swim
            cargo
            rustc
            iverilog
            actionlint
            verilator
            surfer
            ghdl
            pkg-config
            graphviz
            unzip
            nettools
          ]
        );

        extra-env = [
          {
            name = "LD_LIBRARY_PATH";
            value = pkgs.lib.makeLibraryPath (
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
          }
          {
            name = "PATH";
            eval = "$HOME/vivado/2025.1/Vivado/bin:$PATH";
          }
        ];
      };
    };
}
