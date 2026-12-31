#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
run_dir="$(realpath "${1:?Usage: precheck.sh runs/<tag>}")"
export PDK_ROOT="$(realpath "${PDK_ROOT:-$PWD/pdk}")"
export PDK=ihp-sg13cmos5l
top="$(python -c 'import yaml; print(yaml.safe_load(open("info.yaml"))["project"]["top_module"])')"
gds="$run_dir/final/gds/$top.gds"
netlist="$run_dir/final/nl/$top.nl.v"
test -f "$gds"
test -f "$netlist"
cp "$netlist" chip/test/gate_level_netlist.v
# Match the PDK's LibreLane DRC mode. Flattening the tile's many filler
# instances makes the upstream precheck's connectivity extraction very slow.
# This selects the execution mode; it does not disable any rule checks.
export TT_KLAYOUT_BIN="$(command -v klayout)"
klayout_dir="$(mktemp -d)"
trap 'rm -f "$klayout_dir/klayout"; rmdir "$klayout_dir"' EXIT
cat > "$klayout_dir/klayout" <<'EOF'
#!/usr/bin/env bash
exec "$TT_KLAYOUT_BIN" -rd run_mode=deep "$@"
EOF
chmod +x "$klayout_dir/klayout"
export PATH="$klayout_dir:$PATH"
cd tt/precheck
python precheck.py --gds "$gds" --tech "$PDK"
