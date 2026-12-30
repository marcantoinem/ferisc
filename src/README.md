# src/: what the tools look for here

The chip is in [`rtl/`](../rtl/): Spade in `rtl/spade/`, SystemVerilog in
`rtl/sv/`. Two tools have this folder's name built in:

- Tiny Tapeout reads the layout settings from `src/config.json`, and writes
  `user_config.json` and `config_merged.json` next to it. Paths in
  `info.yaml` and `dir::` paths in the settings are relative to this folder.
- Swim compiles the `.spade` files it finds here: each one is a link to
  `rtl/spade/`. A new Spade file needs its link:
  `ln -s ../rtl/spade/x.spade src/`. Linking the folder instead would rename
  every module (`ferisc::spade::...`).
