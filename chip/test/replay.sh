#!/usr/bin/env bash
# Replays the evidence that the documentation quotes, from a clean checkout,
# and prints one line per claim with what this run measured. Run it in the
# simulation shell:
#
#   nix develop .#sim -c make replay
#   nix develop .#sim -c make replay BLIND_SEED=<public random value> BLIND_ROUNDS=50
#   nix develop .#sim -c make replay NETLIST=.../final/nl/x.nl.v LIBERTY=.../typ.lib RTL_DIR=.../chip/sv
#   nix develop .#sim -c make replay RUN_DIR=runs/<tag>   (adds gl-sdf, ~1 h)
#
# Steps: the held-out draw (hashes and seed), the whole-chip and unit tests,
# the held-out protocols and the blind round judged by sigrok, the timing
# contracts and the loader's refusal of late programs, the formal proofs,
# and with NETLIST and LIBERTY the formal equivalence of a routed netlist.
# Logs go to chip/build/replay/. The exit status is 0 only if every step passes.
set -u
cd "$(dirname "$0")/../.."
LOG=chip/build/replay
mkdir -p "$LOG"
: "${BLIND_SEED:=replay-$(date -u +%Y%m%dT%H%M%SZ)}"
: "${BLIND_ROUNDS:=20}"
CARGO=${CARGO:-cargo}
declare -a lines
status=0

# The proofs and the web read the generated Verilog: build it if missing.
[ -f chip/sv/ferisc.sv ] || make tt-sources >"$LOG/tt-sources.log" 2>&1 || { echo "make tt-sources failed, see $LOG/tt-sources.log" >&2; exit 1; }

# step NAME COMMAND...: runs COMMAND, its output to chip/build/replay/NAME.log.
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

# 1. The held-out draws: pool and script hashes, then the draw from the
# seed, for each round (heldout/ is round 1, heldout/round2/ round 2).
heldout_draw() {
    local dir=$1 tests=$2 pool draw seed
    pool=$(sha256sum "$dir/pool.txt" | cut -d' ' -f1)
    draw=$(sha256sum "$dir/draw.py" | cut -d' ' -f1)
    grep -q "$pool" "$dir/README.md" || { echo "$dir/pool.txt hash $pool not the sealed one"; return 1; }
    grep -q "$draw" "$dir/README.md" || { echo "$dir/draw.py hash $draw not the sealed one"; return 1; }
    seed=$(grep -o 'Seed: `[0-9a-f]*`' "$dir/RESULTS.md" | grep -o '[0-9a-f]\{40\}')
    python3 "$dir/draw.py" "$seed" | tee "$LOG/$(basename "$tests" .rs)-draw.txt"
    # The drawn names must be the 8 tests of the round's test file.
    diff <(awk '{print $2}' "$LOG/$(basename "$tests" .rs)-draw.txt" | sort) <(grep -A1 '^#\[test\]' "$tests" | grep -o 'fn [a-z0-9_]*' | cut -c4- | sort)
}
step draw heldout_draw heldout chip/harness/tests/heldout.rs
record draw "round 1 pool and draw.py match their sealed hashes; seed $(grep -o '[0-9a-f]\{40\}' heldout/RESULTS.md | head -1 | cut -c1-7) draws: $(awk '{printf "%s ", $2}' "$LOG/heldout-draw.txt" 2>/dev/null)"
step draw2 heldout_draw heldout/round2 chip/harness/tests/heldout2.rs
record draw2 "round 2 pool and draw.py match their sealed hashes; seed $(grep -o 'Seed: `[0-9a-f]*`' heldout/round2/RESULTS.md | grep -o '[0-9a-f]\{40\}' | cut -c1-7) draws: $(awk '{printf "%s ", $2}' "$LOG/heldout2-draw.txt" 2>/dev/null)"

# 2. Every test of the workspace (whole chip, units, sigrok, held-out, contracts).
step tests "$CARGO" test --manifest-path software/Cargo.toml --release --workspace
record tests "workspace tests: $(passed "$LOG/tests.log")"

# 3. The held-out protocols, each judged by its sigrok decoder.
step heldout "$CARGO" test --manifest-path software/Cargo.toml --release --test heldout
record heldout "held-out protocols read by sigrok: $(grep -c '^test .* ok$' "$LOG/heldout.log") of $(grep -c '^#\[test\]' chip/harness/tests/heldout.rs)"
step heldout2 "$CARGO" test --manifest-path software/Cargo.toml --release --test heldout2
record heldout2 "held-out round 2 read by sigrok: $(grep -c '^test .* ok$' "$LOG/heldout2.log") of $(grep -c '^#\[test\]' chip/harness/tests/heldout2.rs)"
# Round 3: the draw names the 18 judges; the judges, the hand-ins as handed
# in (failures recorded as failures) and the corrected ones.
draw3() {
    local seed; seed=$(grep -o 'Seed: `[0-9a-f]*`' heldout/round3/RESULTS.md | grep -o '[0-9a-f]\{40\}')
    grep -q "$(sha256sum heldout/round3/pool.txt | cut -d' ' -f1)" heldout/round3/README.md || return 1
    grep -q "$(sha256sum heldout/round3/draw.py | cut -d' ' -f1)" heldout/round3/README.md || return 1
    python3 heldout/round3/draw.py "$seed" | tee "$LOG/heldout3-draw.txt"
    diff <(awk '{print $2}' "$LOG/heldout3-draw.txt" | sort) <(grep -oE '(fn |judged!\()judge_[a-z0-9_]+' chip/harness/tests/heldout3.rs | sed 's/.*judge_//' | sort)
}
# The judges as sealed, from the sealing commit: SEAL.txt against its files.
seal3() {
    local commit hash file
    commit=$(git log --diff-filter=A --format=%H -- heldout/round3/SEAL.txt | tail -1)
    [ -n "$commit" ] || { echo "no sealing commit here: a shallow clone?"; return 1; }
    git diff --quiet "$commit" -- heldout/round3/SEAL.txt || { echo "SEAL.txt changed since $commit"; return 1; }
    while read -r hash file; do
        [ "$(git show "$commit:$file" | sha256sum | cut -d' ' -f1)" = "$hash" ] || { echo "$file is not the sealed one"; return 1; }
        echo "$file"
    done < <(grep -E '^[0-9a-f]{64} ' heldout/round3/SEAL.txt)
}
step seal3 seal3
record seal3 "round 3 task sheets, judges and references of the sealing commit match SEAL.txt: $(wc -l <"$LOG/seal3.log") files"
step draw3 draw3
record draw3 "round 3 pool and draw.py match their sealed hashes; 18 judges for the 18 draws"
step heldout3 "$CARGO" test --manifest-path software/Cargo.toml --release --test heldout3
record heldout3 "round 3 (AI authors): $(passed "$LOG/heldout3.log") tests (judges, hand-ins as handed in, corrections)"

# 3b. The programs sigrok has no decoder for, read by community decoders
# at pinned commits (chip/harness/outside_decoders.sh; fetched if missing).
step outside "$CARGO" test --manifest-path software/Cargo.toml --release --test outside_judges
record outside "community sigrok decoders: $(passed "$LOG/outside.log") tests"

# 4. The blind round: frames drawn from BLIND_SEED, decoded by sigrok.
step blind env FERISC_BLIND_SEED="$BLIND_SEED" FERISC_BLIND_ROUNDS="$BLIND_ROUNDS" "$CARGO" test --manifest-path software/Cargo.toml --release --test sigrok blind -- --nocapture
record blind "blind round, seed \"$BLIND_SEED\", $BLIND_ROUNDS draws a protocol: $(passed "$LOG/blind.log") protocols"

# 5. Timing contracts on every parameter value, and the loader's refusals.
step contracts "$CARGO" test --manifest-path software/Cargo.toml --release --test timing_contracts -- --nocapture
sets=$(grep 'parameter sets' "$LOG/contracts.log" | awk '{s += $(NF-2)} END {print s + 0}')
record contracts "contracts: $(passed "$LOG/contracts.log") (incl. late programs refused), $sets parameter sets"

# 6. The formal proofs, on the generated RTL in chip/sv/.
proofs() {
    grep -o 'module \\ferisc::fifo::fifo_held\[[0-9]*\]' chip/sv/ferisc.sv | head -n 1 \
        | sed 's/^module /`define FIFO_HELD /' >chip/formal/fifo_held.vh
    local ok=0 n=0
    for sby in chip/formal/*.sby; do
        # program.sby runs once a program, in the next step.
        [ "$sby" = chip/formal/program.sby ] && continue
        n=$((n + 1))
        if (cd chip/formal && sby -f "$(basename "$sby")" >/dev/null 2>&1); then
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
step programs bash chip/formal/prove_programs.sh
record programs "timing of each library program on the RTL: $(tail -1 "$LOG/programs.log")"

# 7. Optional: the routed netlist against the RTL, formally.
if [ -n "${NETLIST:-}" ] && [ -n "${LIBERTY:-}" ]; then
    step gl-equiv env RTL_DIR="${RTL_DIR:-}" bash chip/test/gl_equiv/run.sh "$NETLIST" "$LIBERTY"
    record gl-equiv "$(grep -E 'proven|EQUIVALENT|NOT' "$LOG/gl-equiv.log" | tail -2 | tr '\n' ' ')"
fi

# 8. Optional: the routed netlist with its SDF delays at 3 corners.
if [ -n "${RUN_DIR:-}" ]; then
    step gl-sdf make -C chip/test/sdf all RUN_DIR="$(cd "$RUN_DIR" && pwd)"
    record gl-sdf "SDF slow/typ/fast at 60 MHz: $(grep -c '^TXN_PASS' "$LOG/gl-sdf.log") lockstep passes, $(grep -c 'FAIL=0' "$LOG/gl-sdf.log") cocotb runs without failure"
fi

echo
echo "ferisc replay ($(git rev-parse --short HEAD 2>/dev/null), logs in $LOG/)"
printf '%s\n' "${lines[@]}"
exit $status
