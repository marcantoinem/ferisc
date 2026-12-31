#!/usr/bin/env bash
# Checks that the per-program proofs (chip/formal/program.sv) can fail: each
# mutant is a program header with one fact of the walk made wrong, and its
# proof must fail. Run like chip/formal/prove_programs.sh.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
work=${WORK:-$root/chip/build/formal-mutants}
rm -rf "$work" && mkdir -p "$work/good" "$work/headers"
cargo run -q --manifest-path "$root/software/Cargo.toml" -p ferisc --example formal_programs -- "$work/good" 2>/dev/null
mutant() { # name, program, sed expression
    sed "$3" "$work/good/$2.vh" > "$work/headers/$1.vh"
    cmp -s "$work/good/$2.vh" "$work/headers/$1.vh" && { echo "$1: the mutation changed nothing"; exit 2; }
    echo "$1" >> "$work/headers/list.txt"
}
# A successor dropped: uart::tx's bit loop (4 goes to 3 or 5).
mutant uart_tx-succ uart_tx "s/8'd4: succ = b == 8'd3 || b == 8'd5;/8'd4: succ = b == 8'd5;/"
# A pin writer dropped: ws2812's first side-set.
mutant ws2812_tx-writer ws2812_tx "s/8'd0, 8'd1, 8'd2, 8'd3: writer/8'd1, 8'd2, 8'd3: writer/"
# A branch target wrong: the second way out of ws2812's bit test.
mutant ws2812_tx-branch ws2812_tx "s/8'd1: succ = b == 8'd3 || b == 8'd2;/8'd1: succ = b == 8'd3 || b == 8'd0;/"
# The jump table of quadrature::counter one entry short.
mutant quadrature-table quadrature_counter "s/8'd65: succ = b < P_LEN;/8'd65: succ = b >= 8'd32 \&\& b < 8'd47;/"
# The chip runs another word than the walk: uart::tx's second word a jmp 0.
mutant uart_tx-word uart_tx "s/8'd1: rom = 16'h[0-9a-f]*;/8'd1: rom = 16'h0000;/"
set +e
HEADERS=$work/headers WORK=$work TASKS=prove "$root/chip/formal/prove_programs.sh" | sed 's/PASS/SURVIVED/; s/FAIL (prove)/KILLED/'
status=${PIPESTATUS[0]}
set -e
[ "$status" -ne 0 ] || exit 1
! grep -q SURVIVED "$work/results.txt"
