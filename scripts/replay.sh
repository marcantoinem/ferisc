#!/usr/bin/env bash
# Replays the evidence that the documentation quotes, from a clean checkout,
# and prints one line per claim with what this run measured. Run it in the
# simulation shell:
#
#   nix develop .#sim -c make replay
#   nix develop .#sim -c make replay BLIND_SEED=<public random value> BLIND_ROUNDS=50
#   nix develop .#sim -c make replay NETLIST=.../final/nl/x.nl.v LIBERTY=.../typ.lib RTL_DIR=.../src
#   nix develop .#sim -c make replay RUN_DIR=runs/<tag>   (adds gl-sdf, ~1 h)
#
# Steps: the held-out draw (hashes and seed), the whole-chip and unit tests,
# the held-out protocols and the blind round judged by sigrok, the timing
# contracts and the loader's refusal of late programs, the formal proofs,
# and with NETLIST and LIBERTY the formal equivalence of a routed netlist.
# Logs go to build/replay/. The exit status is 0 only if every step passes.
set -u
cd "$(dirname "$0")/.."
LOG=build/replay
mkdir -p "$LOG"
: "${BLIND_SEED:=replay-$(date -u +%Y%m%dT%H%M%SZ)}"
: "${BLIND_ROUNDS:=20}"
CARGO=${CARGO:-cargo}
declare -a lines
status=0

# The proofs and the web read the generated Verilog: build it if missing.
[ -f src/ferisc.sv ] || make tt-sources >"$LOG/tt-sources.log" 2>&1 || { echo "make tt-sources failed, see $LOG/tt-sources.log" >&2; exit 1; }

# step NAME COMMAND...: runs COMMAND, its output to build/replay/NAME.log.
step() {
    local name=$1 start=$SECONDS
    shift
    printf '%-10s running...\n' "$name" >&2
    if "$@" >"$LOG/$name.log" 2>&1; then result=PASS; else result=FAIL; status=1; fi
    took=$((SECONDS - start))
}
record() { lines+=("$(printf '%-4s  %-10s %5ss  %s' "$result" "$1" "$took" "$2")"); }

# Sums the "N passed" / "N failed" of cargo's test summaries in a log.
passed() { grep -h '^test result' "$1" | sed 's/.* \([0-9]*\) passed; \([0-9]*\) failed.*/\1 \2/' | awk '{p+=$1; f+=$2} END {printf "%d passed, %d failed", p, f}'; }

# 1. The held-out draw: pool and script hashes, then the draw from the seed.
heldout_draw() {
    local pool draw seed
    pool=$(sha256sum heldout/pool.txt | cut -d' ' -f1)
    draw=$(sha256sum heldout/draw.py | cut -d' ' -f1)
    grep -q "$pool" heldout/README.md || { echo "pool.txt hash $pool not the sealed one"; return 1; }
    grep -q "$draw" heldout/README.md || { echo "draw.py hash $draw not the sealed one"; return 1; }
    seed=$(grep -o 'Seed: `[0-9a-f]*`' heldout/RESULTS.md | grep -o '[0-9a-f]\{40\}')
    python3 heldout/draw.py "$seed" | tee "$LOG/draw.txt"
    # The drawn names, in order, must be the 8 tests of tests/heldout.rs.
    diff <(awk '{print $2}' "$LOG/draw.txt" | sort) <(grep -A1 '^#\[test\]' tests/heldout.rs | grep -o 'fn [a-z0-9_]*' | cut -c4- | sort)
}
step draw heldout_draw
record draw "pool and draw.py match their sealed hashes; seed $(grep -o '[0-9a-f]\{40\}' heldout/RESULTS.md | head -1 | cut -c1-7) draws: $(awk '{printf "%s ", $2}' "$LOG/draw.txt" 2>/dev/null)"

# 2. Every test of the workspace (whole chip, units, sigrok, held-out, contracts).
step tests "$CARGO" test --release --workspace
record tests "workspace tests: $(passed "$LOG/tests.log")"

# 3. The held-out protocols, each judged by its sigrok decoder.
step heldout "$CARGO" test --release --test heldout
record heldout "held-out protocols read by sigrok: $(grep -c '^test .* ok$' "$LOG/heldout.log") of $(grep -c '^#\[test\]' tests/heldout.rs)"

# 3b. The programs sigrok has no decoder for, read by community decoders
# at pinned commits (scripts/outside_decoders.sh; fetched if missing).
step outside "$CARGO" test --release --test outside_judges
record outside "community sigrok decoders: $(passed "$LOG/outside.log") tests"

# 4. The blind round: frames drawn from BLIND_SEED, decoded by sigrok.
step blind env FERISC_BLIND_SEED="$BLIND_SEED" FERISC_BLIND_ROUNDS="$BLIND_ROUNDS" "$CARGO" test --release --test sigrok blind -- --nocapture
record blind "blind round, seed \"$BLIND_SEED\", $BLIND_ROUNDS draws a protocol: $(passed "$LOG/blind.log") protocols"

# 5. Timing contracts on every parameter value, and the loader's refusals.
step contracts "$CARGO" test --release --test timing_contracts -- --nocapture
sets=$(grep 'parameter sets' "$LOG/contracts.log" | awk '{s += $(NF-2)} END {print s + 0}')
record contracts "contracts: $(passed "$LOG/contracts.log") (incl. late programs refused), $sets parameter sets"

# 6. The formal proofs, on the generated RTL in src/.
proofs() {
    grep -o 'module \\ferisc::fifo::fifo_held\[[0-9]*\]' src/ferisc.sv | head -n 1 \
        | sed 's/^module /`define FIFO_HELD /' >formal/fifo_held.vh
    local ok=0 n=0
    for sby in formal/*.sby; do
        n=$((n + 1))
        if (cd formal && sby -f "$(basename "$sby")" >/dev/null 2>&1); then
            ok=$((ok + 1))
            echo "PASS $sby"
        else
            echo "FAIL $sby"
        fi
    done
    echo "$ok of $n"
    [ "$ok" = "$n" ]
}
step formal proofs
record formal "formal proofs: $(tail -1 "$LOG/formal.log")"

# 7. Optional: the routed netlist against the RTL, formally.
if [ -n "${NETLIST:-}" ] && [ -n "${LIBERTY:-}" ]; then
    step gl-equiv env RTL_DIR="${RTL_DIR:-}" bash scripts/gl_equiv/run.sh "$NETLIST" "$LIBERTY"
    record gl-equiv "$(grep -E 'proven|EQUIVALENT|NOT' "$LOG/gl-equiv.log" | tail -2 | tr '\n' ' ')"
fi

# 8. Optional: the routed netlist with its SDF delays at 3 corners.
if [ -n "${RUN_DIR:-}" ]; then
    step gl-sdf make -C test/sdf all RUN_DIR="$(cd "$RUN_DIR" && pwd)"
    record gl-sdf "SDF slow/typ/fast at 60 MHz: $(grep -c '^TXN_PASS' "$LOG/gl-sdf.log") lockstep passes, $(grep -c 'FAIL=0' "$LOG/gl-sdf.log") cocotb runs without failure"
fi

echo
echo "ferisc replay ($(git rev-parse --short HEAD 2>/dev/null), logs in $LOG/)"
printf '%s\n' "${lines[@]}"
exit $status
