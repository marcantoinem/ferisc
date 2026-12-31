#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export PDK_ROOT="${PDK_ROOT:-$PWD/pdk}"
if [[ ! -f tt/tt_tool.py || ! -d "$PDK_ROOT/ihp-sg13cmos5l" ]]; then
    echo "Install the CMOS5L support tools and PDK first; see README.md." >&2
    exit 1
fi
python tt/tt_tool.py --pdk ihp-sg13cmos5l --create-user-config
run_tag="${RUN_TAG:-$(date -u +%Y%m%dT%H%M%SZ)}"
run_dir="$PWD/runs/$run_tag"
if [[ -e "$run_dir" ]]; then
    echo "Run already exists: $run_dir. Choose a different RUN_TAG." >&2
    exit 1
fi
mkdir -p "$run_dir"
# Invoke LibreLane directly: local hardening does not require a Git remote.
python -m librelane --pdk-root "$PDK_ROOT" --pdk ihp-sg13cmos5l \
    --manual-pdk --force-run-dir "$run_dir" src/config_merged.json
printf 'GDS and signoff reports: %s/final\n' "$run_dir"
